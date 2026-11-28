package app.polymath;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.security.MessageDigest;
import java.util.HashSet;
import java.util.Set;

/** Verified, offline-only extraction of the packaged Raphael voice. Worker-only. */
final class PocketAssets {
    private static final long MAX_TOTAL = 1024L * 1024 * 1024;
    static File prepare(Context context) throws Exception {
        byte[] manifest;
        try (InputStream input = context.getAssets().open("raphael/manifest.json")) {
            ByteArrayOutputStream output = new ByteArrayOutputStream();
            byte[] buffer = new byte[1024];
            int count;
            while ((count = input.read(buffer)) != -1) {
                if (output.size() + count > 16384) throw new IOException("Voice manifest is too large");
                output.write(buffer, 0, count);
            }
            manifest = output.toByteArray();
        } catch (FileNotFoundException error) {
            throw new IOException("This APK does not include Raphael. Install the voice-enabled Polymath APK");
        }
        JSONArray entries = new JSONObject(new String(manifest, StandardCharsets.UTF_8)).getJSONArray("files");
        if (entries.length() != 3) throw new IOException("Incomplete bundled Raphael voice");
        Set<String> names = new HashSet<>();
        long total = 0;
        for (int index = 0; index < entries.length(); index++) {
            JSONObject entry = entries.getJSONObject(index);
            String name = entry.getString("name");
            if (!(name.equals("model.safetensors") || name.equals("tokenizer.model") || name.equals("voice.safetensors")) || !names.add(name))
                throw new IOException("Invalid bundled voice file");
            long size = entry.getLong("size");
            if (size <= 0 || size > MAX_TOTAL || !entry.getString("sha256").matches("[0-9a-f]{64}")) throw new IOException("Invalid bundled voice checksum");
            total += size;
        }
        if (total > MAX_TOTAL) throw new IOException("Bundled voice exceeds its storage limit");
        File directory = new File(context.getFilesDir(), "PocketTTS");
        if (!directory.isDirectory() && !directory.mkdirs()) throw new IOException("Could not create private voice storage");
        for (int index = 0; index < entries.length(); index++) {
            JSONObject entry = entries.getJSONObject(index);
            String name = entry.getString("name"), expected = entry.getString("sha256");
            long size = entry.getLong("size");
            File destination = new File(directory, name);
            if (destination.isFile() && destination.length() == size && digest(destination).equals(expected)) continue;
            File temporary = new File(directory, name + ".tmp");
            try {
                if (directory.getUsableSpace() < size + 16 * 1024 * 1024) throw new IOException("Free storage to prepare Raphael (" + ((size + 1048575) / 1048576) + " MB needed)");
                MessageDigest digest = MessageDigest.getInstance("SHA-256");
                long copied = 0;
                try (InputStream input = context.getAssets().open("raphael/" + name); FileOutputStream output = new FileOutputStream(temporary)) {
                    byte[] buffer = new byte[64 * 1024];
                    int count;
                    while ((count = input.read(buffer)) != -1) {
                        copied += count;
                        if (copied > size) throw new IOException("Bundled voice size mismatch");
                        output.write(buffer, 0, count);
                        digest.update(buffer, 0, count);
                    }
                    output.getFD().sync();
                }
                if (copied != size || !hex(digest.digest()).equals(expected)) throw new IOException("Bundled Raphael verification failed. Reinstall the APK");
                Files.move(temporary.toPath(), destination.toPath(), StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
            } finally { temporary.delete(); }
        }
        return directory;
    }
    private static String digest(File file) throws Exception {
        MessageDigest digest = MessageDigest.getInstance("SHA-256");
        try (InputStream input = new FileInputStream(file)) {
            byte[] buffer = new byte[64 * 1024];
            int count;
            while ((count = input.read(buffer)) != -1) digest.update(buffer, 0, count);
        }
        return hex(digest.digest());
    }
    private static String hex(byte[] bytes) {
        StringBuilder result = new StringBuilder();
        for (byte value : bytes) result.append(String.format(java.util.Locale.ROOT, "%02x", value & 255));
        return result.toString();
    }
}
