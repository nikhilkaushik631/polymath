package app.polymath;

import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.provider.OpenableColumns;
import android.widget.EditText;
import android.widget.Toast;
import android.view.KeyEvent;
import androidx.activity.OnBackPressedCallback;
import androidx.core.content.FileProvider;
import androidx.core.view.WindowCompat;
import com.google.androidgamesdk.GameActivity;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.util.Arrays;
import java.util.Comparator;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** Android owns document grants, sharing and the clipboard. Rust owns the editor sessions. */
public final class PolymathActivity extends GameActivity {
    private static final int OPEN = 101, EXPORT = 102;
    private static final long MAX_DOCUMENT = 512L * 1024 * 1024;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final ExecutorService io = Executors.newSingleThreadExecutor();
    private File requests;
    private File pending;
    private File exportSource;
    private boolean destroyed;
    static { System.loadLibrary("polymath_android"); }

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        // GameActivity defaults to an edge-to-edge game surface. Editors need the
        // system bars and the IME outside their touch canvas.
        WindowCompat.setDecorFitsSystemWindows(getWindow(), true);
        getOnBackPressedDispatcher().addCallback(this, new OnBackPressedCallback(true) {
            @Override public void handleOnBackPressed() { queueBackRequest(); }
        });
        requests = new File(getFilesDir(), "platform-requests");
        requests.mkdirs();
        new File(getFilesDir(), "Documents").mkdirs();
        handler.post(poll);
        importIntent(getIntent());
    }
    @Override protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        importIntent(intent);
    }
    private void importIntent(Intent intent) {
        if (intent == null || !Intent.ACTION_VIEW.equals(intent.getAction()) || intent.getData() == null) return;
        Uri uri = intent.getData();
        io.execute(() -> {
            try {
                File file = importDocument(uri);
                writeAtomic(new File(getFilesDir(), "open-document.json"), new JSONObject().put("path", file.getPath()));
            } catch (Exception error) { showError(error); }
        });
    }
    @Override public void onBackPressed() { queueBackRequest(); }
    @Override public boolean dispatchKeyEvent(KeyEvent event) {
        if (event.getKeyCode() == KeyEvent.KEYCODE_BACK) {
            if (event.getAction() == KeyEvent.ACTION_UP) queueBackRequest();
            return true;
        }
        return super.dispatchKeyEvent(event);
    }
    private void queueBackRequest() {
        try { writeAtomic(new File(getFilesDir(), "back-request.json"), new JSONObject()); }
        catch (Exception error) { showError(error); }
    }
    @Override protected void onPause() {
        try { writeAtomic(new File(getFilesDir(), "save-request.json"), new JSONObject()); }
        catch (Exception error) { showError(error); }
        super.onPause();
    }
    @Override protected void onDestroy() {
        destroyed = true;
        if (pending != null) reply(JSONObject.NULL);
        handler.removeCallbacks(poll);
        io.shutdown();
        super.onDestroy();
    }
    private final Runnable poll = new Runnable() {
        @Override public void run() {
            if (destroyed) return;
            File background = new File(getFilesDir(), "background-request");
            if (background.isFile()) {
                background.delete();
                moveTaskToBack(true);
            }
            if (pending == null) {
                File[] files = requests.listFiles((dir, name) -> name.endsWith(".request"));
                if (files != null && files.length > 0) {
                    Arrays.sort(files, Comparator.comparingLong(File::lastModified));
                    pending = files[0];
                    if (!pending.getName().startsWith(android.os.Process.myPid() + "-")) {
                        pending.delete(); pending = null;
                        handler.postDelayed(this, 100); return;
                    }
                    try {
                        if (pending.length() > 4 * 1024 * 1024) throw new IOException("Request is too large");
                        JSONObject request = new JSONObject(new String(Files.readAllBytes(pending.toPath()), StandardCharsets.UTF_8));
                        handle(request.getString("operation"), request.getJSONObject("arguments"));
                    } catch (Exception error) { fail(error); }
                }
            }
            handler.postDelayed(this, 100);
        }
    };
    private void handle(String operation, JSONObject args) throws Exception {
        switch (operation) {
            case "pick":
                String kind = args.getString("kind");
                if (kind.equals("open")) {
                    Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                    intent.addCategory(Intent.CATEGORY_OPENABLE);
                    intent.setType("*/*");
                    intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, args.optBoolean("multiple"));
                    startActivityForResult(intent, OPEN);
                } else if (kind.equals("folder")) {
                    chooseFolder(args, new File(getFilesDir(), "Documents"));
                } else { chooseLocalDestination(args, false, new File(getFilesDir(), "Documents")); }
                break;
            case "export":
                exportSource = ownedFile(args.getString("path"));
                if (!exportSource.isFile()) throw new IOException("Save the document before exporting it");
                Intent export = new Intent(Intent.ACTION_CREATE_DOCUMENT);
                export.addCategory(Intent.CATEGORY_OPENABLE);
                export.setType(args.optString("mime", "application/octet-stream"));
                export.putExtra(Intent.EXTRA_TITLE, exportSource.getName());
                startActivityForResult(export, EXPORT);
                break;
            case "share":
                File shared = ownedFile(args.getString("path"));
                Uri uri = FileProvider.getUriForFile(this, "app.polymath.files", shared);
                Intent share = new Intent(Intent.ACTION_SEND).setType(args.optString("mime", "application/octet-stream"));
                share.putExtra(Intent.EXTRA_STREAM, uri);
                share.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                startActivity(Intent.createChooser(share, "Share a copy"));
                reply(JSONObject.NULL);
                break;
            case "clipboard.get":
                ClipboardManager clipboard = (ClipboardManager) getSystemService(CLIPBOARD_SERVICE);
                ClipData clip = clipboard.getPrimaryClip();
                if (clip == null || clip.getItemCount() == 0) reply(JSONObject.NULL);
                else {
                    ClipData.Item item = clip.getItemAt(0);
                    CharSequence text = args.optString("format").equals("html") ? item.getHtmlText() : item.coerceToText(this);
                    reply(text == null ? JSONObject.NULL : text.toString());
                }
                break;
            case "clipboard.set":
                ClipData content = args.has("html") ? ClipData.newHtmlText("Polymath", args.optString("text"), args.getString("html")) : ClipData.newPlainText("Polymath", args.optString("text"));
                ((ClipboardManager) getSystemService(CLIPBOARD_SERVICE)).setPrimaryClip(content);
                reply(JSONObject.NULL);
                break;
            case "clipboard.clear":
                ((ClipboardManager) getSystemService(CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText("", ""));
                reply(JSONObject.NULL);
                break;
            case "message":
                JSONArray buttons = args.optJSONArray("buttons");
                AlertDialog.Builder message = new AlertDialog.Builder(this).setTitle(args.optString("title", "Polymath"))
                    .setMessage(args.optString("message")).setOnCancelListener(dialog -> reply(JSONObject.NULL));
                if (buttons != null && buttons.length() > 0) message.setPositiveButton(buttons.optString(0), (dialog, which) -> reply(0));
                if (buttons != null && buttons.length() > 1) message.setNegativeButton(buttons.optString(1), (dialog, which) -> reply(1));
                if (buttons != null && buttons.length() > 2) message.setNeutralButton(buttons.optString(2), (dialog, which) -> reply(2));
                message.show();
                break;
            default: throw new IOException("Android operation is unavailable: " + operation);
        }
    }
    private File ownedFile(String path) throws IOException {
        File file = new File(path).getCanonicalFile();
        String root = getFilesDir().getCanonicalPath() + File.separator;
        if (!file.getPath().startsWith(root)) throw new IOException("File is outside Polymath's working library");
        return file;
    }
    private void chooseFolder(JSONObject args, File directory) {
        File root = new File(getFilesDir(), "Documents");
        File[] children = directory.listFiles(File::isDirectory);
        if (children == null) children = new File[0];
        Arrays.sort(children, Comparator.comparing(File::getName, String.CASE_INSENSITIVE_ORDER));
        final File[] folders = Arrays.copyOf(children, Math.min(children.length, 1000));
        final boolean parent = !directory.equals(root);
        String[] names = new String[folders.length + (parent ? 1 : 0)];
        if (parent) names[0] = "Parent folder";
        for (int i = 0; i < folders.length; i++) names[i + (parent ? 1 : 0)] = folders[i].getName();
        new AlertDialog.Builder(this).setTitle(directory.equals(root) ? "Polymath files" : directory.getName())
            .setItems(names, (dialog, which) -> chooseFolder(args, parent && which == 0 ? directory.getParentFile() : folders[which - (parent ? 1 : 0)]))
            .setPositiveButton("Use this folder", (dialog, which) -> reply(new JSONArray().put(directory.getPath())))
            .setNeutralButton("New folder", (dialog, which) -> chooseLocalDestination(args, true, directory))
            .setNegativeButton("Cancel", (dialog, which) -> reply(new JSONArray()))
            .setOnCancelListener(dialog -> reply(new JSONArray())).show();
    }
    private void chooseLocalDestination(JSONObject args, boolean folder, File directory) {
        EditText name = new EditText(this);
        name.setSingleLine(true);
        name.setText(args.optString("name", folder ? "Exports" : "Untitled"));
        new AlertDialog.Builder(this).setTitle(folder ? "New output folder" : "Save in Polymath")
            .setMessage("Saved on this device. Use Export to save a copy elsewhere.")
            .setView(name).setNegativeButton("Cancel", (d, w) -> reply(new JSONArray()))
            .setPositiveButton("Save", (d, w) -> {
                try {
                    String filename = cleanName(name.getText().toString());
                    JSONArray extensions = args.optJSONArray("extensions");
                    if (!folder && filename.indexOf('.') < 0 && extensions != null && extensions.length() > 0) {
                        String extension = extensions.optString(0);
                        if (extension.matches("[A-Za-z0-9]{1,12}")) filename += "." + extension;
                    }
                    File destination = unique(directory, filename);
                    if (folder && !destination.mkdirs()) throw new IOException("Could not create folder");
                    reply(new JSONArray().put(destination.getPath()));
                } catch (Exception error) { fail(error); }
            }).setOnCancelListener(d -> reply(new JSONArray())).show();
    }
    private static String cleanName(String name) throws IOException {
        name = name.replaceAll("[\\\\/\\p{Cntrl}]", "_").trim();
        if (name.isEmpty() || name.equals(".") || name.equals("..") || name.length() > 180) throw new IOException("Choose a name between 1 and 180 characters");
        return name;
    }
    private File unique(File directory, String name) throws IOException {
        if (!directory.isDirectory() && !directory.mkdirs()) throw new IOException("Could not prepare document storage");
        File candidate = new File(directory, name);
        int dot = name.lastIndexOf('.');
        String stem = dot > 0 ? name.substring(0, dot) : name;
        String extension = dot > 0 ? name.substring(dot) : "";
        for (int index = 1; candidate.exists() && index <= 10000; index++) candidate = new File(directory, stem + " (" + index + ")" + extension);
        if (candidate.exists()) throw new IOException("Too many files with this name");
        return candidate;
    }
    private File importDocument(Uri uri) throws Exception {
        if (!"content".equals(uri.getScheme())) throw new IOException("Choose a file through Android's document picker");
        String name = "Document";
        try (Cursor cursor = getContentResolver().query(uri, new String[]{OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) {
                name = cleanName(cursor.getString(0));
                if (!cursor.isNull(1) && cursor.getLong(1) > MAX_DOCUMENT) throw new IOException("This file exceeds the 512 MB import limit");
            }
        }
        File result = unique(new File(getFilesDir(), "Documents"), name);
        File temporary = File.createTempFile("import-", ".partial", getCacheDir());
        try {
            try (InputStream input = getContentResolver().openInputStream(uri); OutputStream output = new FileOutputStream(temporary)) {
                if (input == null) throw new IOException("Android could not open this file");
                copy(input, output);
            }
            Files.move(temporary.toPath(), result.toPath());
            return result;
        } finally { temporary.delete(); }
    }
    private static void copy(InputStream input, OutputStream output) throws IOException {
        byte[] buffer = new byte[65536]; long total = 0; int count;
        while ((count = input.read(buffer)) != -1) {
            total += count;
            if (total > MAX_DOCUMENT) throw new IOException("This file exceeds the 512 MB limit");
            output.write(buffer, 0, count);
        }
        output.flush();
    }
    @Override protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != OPEN && requestCode != EXPORT) return;
        if (resultCode != RESULT_OK || data == null) { reply(new JSONArray()); return; }
        final File request = pending;
        final File source = exportSource;
        io.execute(() -> {
            try {
                if (requestCode == OPEN) {
                    JSONArray paths = new JSONArray();
                    ClipData clips = data.getClipData();
                    if (clips != null) {
                        if (clips.getItemCount() > 64) throw new IOException("Choose up to 64 files at a time");
                        for (int i = 0; i < clips.getItemCount(); i++) paths.put(importDocument(clips.getItemAt(i).getUri()).getPath());
                    } else if (data.getData() != null) paths.put(importDocument(data.getData()).getPath());
                    handler.post(() -> { if (!destroyed && pending == request) reply(paths); });
                } else {
                    Uri uri = data.getData();
                    if (uri == null || source == null) throw new IOException("No export destination was selected");
                    try (InputStream input = new FileInputStream(source); OutputStream output = getContentResolver().openOutputStream(uri, "wt")) {
                        if (output == null) throw new IOException("Android could not write to that destination");
                        copy(input, output);
                    }
                    handler.post(() -> { if (!destroyed && pending == request) reply(Boolean.TRUE); });
                }
            } catch (Exception error) { handler.post(() -> { if (!destroyed && pending == request) fail(error); }); }
        });
    }
    private static void writeAtomic(File destination, JSONObject value) throws Exception {
        File temporary = new File(destination.getParentFile(), destination.getName() + ".tmp");
        try (FileOutputStream output = new FileOutputStream(temporary)) {
            output.write(value.toString().getBytes(StandardCharsets.UTF_8));
            output.getFD().sync();
        }
        Files.move(temporary.toPath(), destination.toPath(), StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
    }
    private void reply(Object result) {
        try { finish(new JSONObject().put("result", result)); }
        catch (Exception error) { showError(error); pending = null; }
    }
    private void fail(Exception error) {
        try { finish(new JSONObject().put("error", error.getMessage() == null ? "Android operation failed" : error.getMessage())); }
        catch (Exception writeError) { showError(writeError); pending = null; }
    }
    private void finish(JSONObject value) throws Exception {
        File request = pending;
        if (request != null) {
            File reply = new File(requests, request.getName().replace(".request", ".reply"));
            writeAtomic(reply, value);
            request.delete();
        }
        pending = null;
        exportSource = null;
    }
    private void showError(Exception error) {
        handler.post(() -> Toast.makeText(this, error.getMessage() == null ? "Could not complete this action" : error.getMessage(), Toast.LENGTH_LONG).show());
    }
}
