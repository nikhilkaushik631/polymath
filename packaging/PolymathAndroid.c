/* Local MTP worker. USB/library faults stay outside the application process.
 * SPDX-License-Identifier: MIT OR Apache-2.0
 * stdout is newline-delimited JSON; libmtp diagnostics go to stderr.
 */
#include <libmtp.h>
#include <sys/stat.h>
#include <fcntl.h>
#include <unistd.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <errno.h>
#include <time.h>

static FILE *wire;
static void string(const char *s) {
    fputc('"', wire);
    for (const unsigned char *p = (const unsigned char *)(s ? s : ""); *p; p++) {
        if (*p == '"' || *p == '\\') fprintf(wire, "\\%c", *p);
        else if (*p < 32) fprintf(wire, "\\u%04x", *p);
        else fputc(*p, wire);
    }
    fputc('"', wire);
}
static int fail(const char *s) {
    fputs("{\"kind\":\"error\",\"message\":", wire); string(s); fputs("}\n", wire);
    return 1;
}
static int done(void) { fputs("{\"kind\":\"done\"}\n", wire); return 0; }
static int number(const char *s, uint32_t *out) {
    char *end = NULL; errno = 0;
    unsigned long long n = strtoull(s, &end, 10);
    if (errno || !*s || *s == '-' || *end || n > UINT32_MAX) return 0;
    *out = (uint32_t)n; return 1;
}
static int safe_name(const char *s) {
    return s && *s && strcmp(s, ".") && strcmp(s, "..") && !strchr(s, '/') && !strchr(s, '\\');
}
static int progress(uint64_t sent, uint64_t total, const void *unused) {
    (void)unused;
    static unsigned last = 101;
    static time_t last_update = 0;
    time_t now = time(NULL);
    unsigned pct = total ? (unsigned)((long double)sent * 100 / total) : 0;
    if (pct != last || now != last_update) {
        fprintf(wire, "{\"kind\":\"progress\",\"percent\":%u}\n", pct > 100 ? 100 : pct);
        last = pct;
        last_update = now;
    }
    return 0;
}
static void free_files(LIBMTP_file_t *file) {
    while (file) { LIBMTP_file_t *next = file->next; LIBMTP_destroy_file_t(file); file = next; }
}
static int operate(LIBMTP_mtpdevice_t *dev, int argc, char **argv) {
    const char *op = argv[1];
    char *serial = LIBMTP_Get_Serialnumber(dev);
    if (!serial || !*serial) { free(serial); return fail("The phone did not provide an identity. Unlock it, choose File transfer, then reconnect."); }
    if (!strcmp(op, "storage")) {
        if (LIBMTP_Get_Storage(dev, 0) != 0) { free(serial); return fail("Could not read phone storage. Unlock the phone and allow file access."); }
        fputs("{\"kind\":\"identity\",\"serial\":", wire); string(serial); fputs("}\n", wire);
        free(serial);
        for (LIBMTP_devicestorage_t *s = dev->storage; s; s = s->next) {
            fprintf(wire, "{\"kind\":\"storage\",\"id\":%u,\"free\":%" PRIu64 ",\"writable\":%s,\"name\":", s->id, s->FreeSpaceInBytes, s->AccessCapability == 0 ? "true" : "false");
            string(s->StorageDescription ? s->StorageDescription : "Phone storage"); fputs("}\n", wire);
        }
        return done();
    }
    if (argc < 7 || strcmp(serial, argv[4])) { free(serial); return fail("The connected phone changed. Refresh devices before continuing."); }
    free(serial);
    uint32_t storage, parent;
    if (!number(argv[5], &storage) || !number(argv[6], &parent)) return fail("Invalid folder selection.");
    if (LIBMTP_Get_Storage(dev, 0) != 0) return fail("Storage is unavailable. Reconnect the unlocked phone.");
    LIBMTP_devicestorage_t *store = dev->storage;
    while (store && store->id != storage) store = store->next;
    if (!store) return fail("The selected storage is no longer available.");
    if (parent != LIBMTP_FILES_AND_FOLDERS_ROOT) {
        LIBMTP_file_t *p = LIBMTP_Get_Filemetadata(dev, parent);
        int valid = p && p->storage_id == storage && p->filetype == LIBMTP_FILETYPE_FOLDER;
        if (p) LIBMTP_destroy_file_t(p);
        if (!valid) return fail("The folder changed. Return to storage and refresh.");
    }
    if (!strcmp(op, "list") || !strcmp(op, "upload")) {
        LIBMTP_Clear_Errorstack(dev);
        LIBMTP_file_t *files = LIBMTP_Get_Files_And_Folders(dev, storage, parent);
        if (LIBMTP_Get_Errorstack(dev)) { free_files(files); return fail("Could not list this folder. Unlock the phone, or refresh after reconnecting."); }
        unsigned count = 0;
        for (LIBMTP_file_t *f = files; f; f = f->next) {
            if (++count > 10000) { free_files(files); return fail("This folder has more than 10,000 entries. Choose a smaller folder."); }
            if (!strcmp(op, "list")) {
                fprintf(wire, "{\"kind\":\"entry\",\"id\":%u,\"size\":%" PRIu64 ",\"folder\":%s,\"name\":", f->item_id, f->filesize, f->filetype == LIBMTP_FILETYPE_FOLDER ? "true" : "false");
                string(f->filename); fputs("}\n", wire);
            } else if (argc == 9 && f->filename && !strcasecmp(f->filename, argv[8])) {
                free_files(files); return fail("A file with this name already exists on the phone. Rename your local copy first.");
            }
        }
        free_files(files);
        if (!strcmp(op, "list")) return done();
        if (argc != 9 || !safe_name(argv[8])) return fail("Invalid upload filename.");
        if (store->AccessCapability != 0) return fail("This phone storage is read-only.");
        int fd = open(argv[7], O_RDONLY | O_NOFOLLOW);
        struct stat st;
        if (fd < 0) return fail("Cannot open the selected local file.");
        if (fstat(fd, &st) != 0 || !S_ISREG(st.st_mode) || st.st_size < 0) { close(fd); return fail("Choose a regular local file."); }
        if ((uint64_t)st.st_size > store->FreeSpaceInBytes) { close(fd); return fail("There is not enough free space on the phone."); }
        LIBMTP_file_t *f = LIBMTP_new_file_t();
        if (!f) { close(fd); return fail("Could not prepare the file transfer."); }
        f->filename = strdup(argv[8]); f->filesize = (uint64_t)st.st_size;
        f->storage_id = storage; f->parent_id = parent == LIBMTP_FILES_AND_FOLDERS_ROOT ? 0 : parent;
        f->filetype = LIBMTP_FILETYPE_UNKNOWN;
        if (!f->filename) { close(fd); LIBMTP_destroy_file_t(f); return fail("Could not prepare the filename."); }
        int result = LIBMTP_Send_File_From_File_Descriptor(dev, fd, f, progress, NULL);
        close(fd); LIBMTP_destroy_file_t(f);
        if (result) return fail("Copy to phone failed. A partial file may remain on the phone; inspect it before retrying.");
        return done();
    }
    if (!strcmp(op, "download")) {
        uint32_t id;
        if (argc != 11 || !number(argv[7], &id) || !safe_name(argv[9])) return fail("Invalid download selection.");
        LIBMTP_file_t *f = LIBMTP_Get_Filemetadata(dev, id);
        char size[32]; snprintf(size, sizeof(size), "%" PRIu64, f ? f->filesize : 0);
        int valid = f && f->filetype != LIBMTP_FILETYPE_FOLDER && f->storage_id == storage &&
            (f->parent_id == parent || (parent == LIBMTP_FILES_AND_FOLDERS_ROOT && f->parent_id == 0)) &&
            f->filename && !strcmp(f->filename, argv[9]) && !strcmp(size, argv[10]);
        if (f) LIBMTP_destroy_file_t(f);
        if (!valid) return fail("The selected file changed. Refresh the folder before copying.");
        int fd = open(argv[8], O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW, 0600);
        if (fd < 0) return fail("Cannot create the local temporary copy.");
        int result = LIBMTP_Get_File_To_File_Descriptor(dev, id, fd, progress, NULL);
        int sync_result = fsync(fd); close(fd);
        if (result || sync_result) { unlink(argv[8]); return fail("Copy from phone failed. No destination file was replaced."); }
        return done();
    }
    return fail("Unknown Android operation.");
}
int main(int argc, char **argv) {
    int output = dup(STDOUT_FILENO);
    if (output < 0 || dup2(STDERR_FILENO, STDOUT_FILENO) < 0) return 2;
    wire = fdopen(output, "w"); if (!wire) return 2;
    setvbuf(wire, NULL, _IOLBF, 0);
    if (argc < 2) return fail("Missing Android operation.");
    LIBMTP_Init();
    LIBMTP_raw_device_t *raw = NULL; int count = 0;
    LIBMTP_error_number_t err = LIBMTP_Detect_Raw_Devices(&raw, &count);
    if (err != LIBMTP_ERROR_NONE && err != LIBMTP_ERROR_NO_DEVICE_ATTACHED) { free(raw); return fail("USB discovery failed. Reconnect the phone and close other Android transfer apps."); }
    if (!strcmp(argv[1], "devices")) {
        for (int i = 0; i < count; i++) {
            fprintf(wire, "{\"kind\":\"device\",\"bus\":%u,\"number\":%u,\"name\":", raw[i].bus_location, raw[i].devnum);
            string(raw[i].device_entry.product ? raw[i].device_entry.product : "Android phone"); fputs("}\n", wire);
        }
        free(raw); return done();
    }
    uint32_t bus, num;
    if (argc < 4 || !number(argv[2], &bus) || !number(argv[3], &num)) { free(raw); return fail("Invalid phone selection."); }
    LIBMTP_mtpdevice_t *dev = NULL;
    for (int i = 0; i < count; i++) if (raw[i].bus_location == bus && raw[i].devnum == num) {
        dev = LIBMTP_Open_Raw_Device_Uncached(&raw[i]); break;
    }
    free(raw);
    if (!dev) return fail("Phone unavailable. Unlock it, choose File transfer, and close other apps using the phone.");
    int result = operate(dev, argc, argv);
    LIBMTP_Release_Device(dev);
    return result;
}
