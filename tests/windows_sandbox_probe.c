/* SPDX-License-Identifier: MIT OR Apache-2.0 */
#define WIN32_LEAN_AND_MEAN
#include <winsock2.h>
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <wchar.h>

static int fail(const char *check, unsigned long error) {
    fprintf(stderr, "FAIL %s (%lu)\n", check, error);
    return 1;
}

static int verify_container_token(void) {
    HANDLE token;
    DWORD size, is_container = 0;
    union {
        TOKEN_GROUPS groups;
        unsigned char bytes[1024];
    } capabilities = { 0 };
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &token)) return fail("open sandbox token", GetLastError());
    BOOL queried = GetTokenInformation(token, TokenIsAppContainer, &is_container, sizeof(is_container), &size) &&
        GetTokenInformation(token, TokenCapabilities, &capabilities, sizeof(capabilities), &size);
    DWORD error = GetLastError();
    CloseHandle(token);
    if (!queried || !is_container || capabilities.groups.GroupCount != 0) return fail("capability-free AppContainer token", error);
    puts("PASS capability-free AppContainer token");
    return 0;
}

static int denied_open(const wchar_t *path, DWORD access, const char *check) {
    HANDLE file = CreateFileW(path, access, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
    if (file != INVALID_HANDLE_VALUE) {
        CloseHandle(file);
        return fail(check, ERROR_SUCCESS);
    }
    DWORD error = GetLastError();
    if (error != ERROR_ACCESS_DENIED) return fail(check, error);
    printf("PASS %s\n", check);
    return 0;
}

static int verify_loopback(unsigned short port) {
    WSADATA data;
    int error = WSAStartup(MAKEWORD(2, 2), &data);
    if (error) return fail("initialize Winsock", error);
    SOCKET connection = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    if (connection == INVALID_SOCKET) {
        error = WSAGetLastError();
        WSACleanup();
        if (error == WSAEACCES) { puts("PASS socket access denied"); return 0; }
        return fail("socket creation", error);
    }
    struct sockaddr_in address = { 0 };
    address.sin_family = AF_INET;
    address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    address.sin_port = htons(port);
    u_long nonblocking = 1;
    if (ioctlsocket(connection, FIONBIO, &nonblocking) == SOCKET_ERROR) {
        error = WSAGetLastError();
        closesocket(connection);
        WSACleanup();
        return fail("nonblocking loopback socket", error);
    }
    int result = connect(connection, (const struct sockaddr *)&address, sizeof(address));
    error = WSAGetLastError();
    if (result == SOCKET_ERROR && error == WSAEWOULDBLOCK) {
        fd_set writable, failed;
        FD_ZERO(&writable);
        FD_ZERO(&failed);
        FD_SET(connection, &writable);
        FD_SET(connection, &failed);
        const struct timeval deadline = { 2, 0 };
        int ready = select(0, NULL, &writable, &failed, &deadline);
        if (ready == 0) error = WSAETIMEDOUT;
        else if (ready == SOCKET_ERROR) error = WSAGetLastError();
        else {
            int size = sizeof(error);
            if (getsockopt(connection, SOL_SOCKET, SO_ERROR, (char *)&error, &size) == SOCKET_ERROR) error = WSAGetLastError();
        }
    }
    closesocket(connection);
    WSACleanup();
    if (result != SOCKET_ERROR || (error != WSAEACCES && error != WSAETIMEDOUT)) return fail("loopback access denied", error);
    printf("PASS loopback blocked (%d)\n", error);
    return 0;
}

static int verify_access(const wchar_t *private_path, const wchar_t *source, const wchar_t *output, unsigned short port) {
    if (verify_container_token()) return 1;
    HANDLE input = CreateFileW(source, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
    if (input == INVALID_HANDLE_VALUE) return fail("read staged source", GetLastError());
    CloseHandle(input);
    if (denied_open(source, GENERIC_WRITE, "staged source write denied")) return 1;
    if (denied_open(private_path, GENERIC_READ, "unrelated private file read denied")) return 1;

    HANDLE file = CreateFileW(output, GENERIC_WRITE, 0, NULL, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, NULL);
    if (file == INVALID_HANDLE_VALUE) return fail("create sandbox output", GetLastError());
    static const char payload[] = "probe output";
    DWORD written;
    BOOL ok = WriteFile(file, payload, sizeof(payload) - 1, &written, NULL);
    DWORD error = GetLastError();
    CloseHandle(file);
    if (!ok || written != sizeof(payload) - 1) return fail("write sandbox output", error);
    puts("PASS sandbox output writable");
    return verify_loopback(port);
}

static int spawn_tree(const wchar_t *report) {
    wchar_t executable[MAX_PATH], command[MAX_PATH + 32];
    DWORD count = GetModuleFileNameW(NULL, executable, MAX_PATH);
    if (count == 0 || count >= MAX_PATH) return fail("probe executable path", GetLastError());
    if (swprintf_s(command, sizeof(command) / sizeof(command[0]), L"\"%ls\" --hang", executable) < 0) return 1;
    STARTUPINFOW startup = { sizeof(startup) };
    PROCESS_INFORMATION child;
    if (!CreateProcessW(executable, command, NULL, NULL, FALSE, CREATE_NO_WINDOW, NULL, NULL, &startup, &child))
        return fail("create sandbox grandchild", GetLastError());
    FILE *out;
    errno_t error = _wfopen_s(&out, report, L"w");
    if (error) return fail("write synthetic process report", error);
    fprintf(out, "%lu %lu", GetCurrentProcessId(), child.dwProcessId);
    fclose(out);
    CloseHandle(child.hThread);
    CloseHandle(child.hProcess);
    Sleep(INFINITE);
    return 1;
}

int wmain(int argc, wchar_t **argv) {
    setvbuf(stdout, NULL, _IONBF, 0);
    if (argc == 6 && wcscmp(argv[1], L"--access") == 0) return verify_access(argv[2], argv[3], argv[4], (unsigned short)_wtoi(argv[5]));
    if (argc == 3 && wcscmp(argv[1], L"--spawn-tree") == 0) return spawn_tree(argv[2]);
    if (argc == 2 && wcscmp(argv[1], L"--hang") == 0) { Sleep(INFINITE); return 1; }
    return 2;
}
