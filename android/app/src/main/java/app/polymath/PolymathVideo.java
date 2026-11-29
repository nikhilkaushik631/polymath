package app.polymath;

import android.app.Dialog;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.media.MediaExtractor;
import android.media.MediaFormat;
import android.media.MediaMetadataRetriever;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.view.ViewGroup;
import android.view.Window;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import androidx.media3.common.AudioAttributes;
import androidx.media3.common.C;
import androidx.media3.common.MediaItem;
import androidx.media3.common.MimeTypes;
import androidx.media3.common.PlaybackException;
import androidx.media3.common.Player;
import androidx.media3.effect.Presentation;
import androidx.media3.exoplayer.ExoPlayer;
import androidx.media3.transformer.Composition;
import androidx.media3.transformer.EditedMediaItem;
import androidx.media3.transformer.EditedMediaItemSequence;
import androidx.media3.transformer.Effects;
import androidx.media3.transformer.ExportException;
import androidx.media3.transformer.ExportResult;
import androidx.media3.transformer.ProgressHolder;
import androidx.media3.transformer.Transformer;
import androidx.media3.ui.PlayerView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/** Device codecs only. Every source/output is confined to the app's private working library. */
final class PolymathVideo {
    private final PolymathActivity activity;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private ExoPlayer player;
    private Dialog preview;
    private Transformer transformer;
    private File exportDirectory;
    private File exportFile;
    private long exportStarted;
    private long exportGeneration;
    private boolean closed;

    PolymathVideo(PolymathActivity activity) { this.activity = activity; }

    private File owned(String path) throws IOException {
        File file = new File(path).getCanonicalFile();
        String files = activity.getFilesDir().getCanonicalPath() + File.separator;
        String cache = activity.getCacheDir().getCanonicalPath() + File.separator;
        if (!file.getPath().startsWith(files) && !file.getPath().startsWith(cache))
            throw new IOException("Choose a file from Polymath's working library");
        return file;
    }
    private File source(String path) throws IOException {
        File file = owned(path);
        if (!file.isFile() || file.length() == 0 || file.length() > 512L * 1024 * 1024)
            throw new IOException("Choose a readable video smaller than 512 MB");
        return file;
    }
    private static double metadata(MediaMetadataRetriever reader, int key, double fallback) {
        try { return Double.parseDouble(reader.extractMetadata(key)); }
        catch (Exception ignored) { return fallback; }
    }
    JSONObject probe(String path) throws Exception {
        File file = source(path);
        MediaMetadataRetriever reader = new MediaMetadataRetriever();
        try {
            reader.setDataSource(file.getPath());
            double duration = metadata(reader, MediaMetadataRetriever.METADATA_KEY_DURATION, 0) / 1000.0;
            int width = (int) metadata(reader, MediaMetadataRetriever.METADATA_KEY_VIDEO_WIDTH, 0);
            int height = (int) metadata(reader, MediaMetadataRetriever.METADATA_KEY_VIDEO_HEIGHT, 0);
            int rotation = (int) metadata(reader, MediaMetadataRetriever.METADATA_KEY_VIDEO_ROTATION, 0);
            if (rotation == 90 || rotation == 270) { int previous = width; width = height; height = previous; }
            String video = null, audio = null;
            MediaExtractor extractor = new MediaExtractor();
            try {
                extractor.setDataSource(file.getPath());
                for (int i = 0; i < extractor.getTrackCount(); i++) {
                    MediaFormat format = extractor.getTrackFormat(i);
                    String mime = format.getString(MediaFormat.KEY_MIME);
                    if (mime != null && mime.startsWith("video/")) video = mime;
                    if (mime != null && mime.startsWith("audio/")) audio = mime;
                    if (format.containsKey(MediaFormat.KEY_DURATION)) duration = Math.max(duration, format.getLong(MediaFormat.KEY_DURATION) / 1000000.0);
                }
            } finally { extractor.release(); }
            if (!Double.isFinite(duration) || duration <= 0) throw new IOException("The media duration is unavailable");
            return new JSONObject().put("duration", duration).put("width", width).put("height", height)
                .put("fps", metadata(reader, MediaMetadataRetriever.METADATA_KEY_CAPTURE_FRAMERATE, 30))
                .put("has_video", video != null).put("has_audio", audio != null)
                .put("video_codec", video == null ? JSONObject.NULL : video)
                .put("audio_codec", audio == null ? JSONObject.NULL : audio);
        } finally { reader.release(); }
    }
    JSONObject thumbnail(JSONObject args) throws Exception {
        File input = source(args.getString("path"));
        double seconds = args.getDouble("seconds");
        if (!Double.isFinite(seconds) || seconds < 0) throw new IOException("Invalid preview position");
        int edge = Math.max(64, Math.min(args.optInt("maxWidth", 640), 1024));
        File directory = new File(activity.getCacheDir(), "video-frames");
        if (!directory.isDirectory() && !directory.mkdirs()) throw new IOException("Cannot prepare video preview");
        MediaMetadataRetriever reader = new MediaMetadataRetriever();
        try {
            reader.setDataSource(input.getPath());
            int width = Math.max(1, (int) metadata(reader, MediaMetadataRetriever.METADATA_KEY_VIDEO_WIDTH, 1));
            int height = Math.max(1, (int) metadata(reader, MediaMetadataRetriever.METADATA_KEY_VIDEO_HEIGHT, 1));
            double scale = Math.min(1.0, (double) edge / Math.max(width, height));
            Bitmap frame;
            if (android.os.Build.VERSION.SDK_INT >= 27) {
                frame = reader.getScaledFrameAtTime((long) (seconds * 1000000), MediaMetadataRetriever.OPTION_CLOSEST,
                    Math.max(1, (int) (width * scale)), Math.max(1, (int) (height * scale)));
            } else {
                // API 26 cannot request a scaled decode. Bound its full-frame allocation.
                if ((long) width * height > 16777216) throw new IOException("Preview this high-resolution clip in the player on Android 8.0");
                frame = reader.getFrameAtTime((long) (seconds * 1000000), MediaMetadataRetriever.OPTION_CLOSEST);
                if (frame != null && Math.max(frame.getWidth(), frame.getHeight()) > edge) {
                    double ratio = (double) edge / Math.max(frame.getWidth(), frame.getHeight());
                    Bitmap scaled = Bitmap.createScaledBitmap(frame, Math.max(1, (int) (frame.getWidth() * ratio)),
                        Math.max(1, (int) (frame.getHeight() * ratio)), true);
                    if (scaled != frame) frame.recycle();
                    frame = scaled;
                }
            }
            if (frame == null) throw new IOException("This video has no readable preview frame");
            File output = File.createTempFile("frame-", ".png", directory);
            try (FileOutputStream stream = new FileOutputStream(output)) {
                if (!frame.compress(Bitmap.CompressFormat.PNG, 100, stream)) throw new IOException("Cannot encode preview frame");
            } catch (Exception error) { output.delete(); throw error; }
            finally { frame.recycle(); }
            return new JSONObject().put("path", output.getPath());
        } finally { reader.release(); }
    }
    private List<MediaItem> mediaItems(JSONArray clips) throws Exception {
        if (clips.length() < 1 || clips.length() > 64) throw new IOException("Choose between 1 and 64 clips");
        List<MediaItem> items = new ArrayList<>();
        for (int i = 0; i < clips.length(); i++) {
            JSONObject clip = clips.getJSONObject(i);
            File file = source(clip.getString("path"));
            double start = clip.getDouble("start"), end = clip.getDouble("end");
            if (!Double.isFinite(start) || !Double.isFinite(end) || start < 0 || end - start < 0.1 || end > 86400)
                throw new IOException("A clip has invalid trim points");
            items.add(new MediaItem.Builder().setUri(Uri.fromFile(file)).setClippingConfiguration(
                new MediaItem.ClippingConfiguration.Builder().setStartPositionMs(Math.round(start * 1000))
                    .setEndPositionMs(Math.round(end * 1000)).build()).build());
        }
        return items;
    }
    void play(JSONObject args) throws Exception {
        if (closed) throw new IOException("Reopen Polymath to play video");
        if (transformer != null) throw new IOException("Wait for the export to finish before previewing");
        JSONArray clips = args.getJSONArray("clips");
        List<MediaItem> items = mediaItems(clips);
        closePreview();
        ExoPlayer current = new ExoPlayer.Builder(activity).setUsePlatformDiagnostics(false).build();
        current.setAudioAttributes(new AudioAttributes.Builder().setUsage(C.USAGE_MEDIA)
            .setContentType(C.AUDIO_CONTENT_TYPE_MOVIE).build(), true);
        current.setHandleAudioBecomingNoisy(true);
        boolean muted = args.optBoolean("mute", false);
        current.setVolume(muted || !clips.getJSONObject(0).optBoolean("audio", true) ? 0 : 1);
        player = current;
        Dialog dialog = new Dialog(activity);
        preview = dialog;
        dialog.requestWindowFeature(Window.FEATURE_NO_TITLE);
        LinearLayout column = new LinearLayout(activity);
        column.setOrientation(LinearLayout.VERTICAL);
        column.setBackgroundColor(Color.rgb(22, 22, 22));
        int gap = Math.round(12 * activity.getResources().getDisplayMetrics().density);
        TextView title = new TextView(activity);
        title.setText("Preview cut"); title.setTextSize(18); title.setTextColor(Color.WHITE);
        title.setPadding(gap, gap, gap, gap);
        column.addView(title);
        PlayerView view = new PlayerView(activity);
        view.setPlayer(current);
        view.setKeepContentOnPlayerReset(true);
        view.setShowNextButton(true); view.setShowPreviousButton(true);
        column.addView(view, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1));
        TextView error = new TextView(activity);
        error.setTextColor(Color.rgb(245, 180, 170)); error.setPadding(gap, 0, gap, gap);
        column.addView(error);
        current.addListener(new Player.Listener() {
            @Override public void onMediaItemTransition(MediaItem item, int reason) {
                JSONObject clip = clips.optJSONObject(current.getCurrentMediaItemIndex());
                current.setVolume(muted || clip == null || !clip.optBoolean("audio", true) ? 0 : 1);
            }
            @Override public void onPlayerError(PlaybackException failure) {
                error.setText("This device could not play the video: " + failure.getErrorCodeName());
            }
        });
        Button done = new Button(activity); done.setText("Done");
        done.setMinHeight(Math.round(48 * activity.getResources().getDisplayMetrics().density));
        done.setOnClickListener(v -> dialog.dismiss());
        column.addView(done, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        dialog.setContentView(column);
        dialog.setOnDismissListener(d -> { view.setPlayer(null); current.release(); if (player == current) player = null; if (preview == dialog) preview = null; });
        dialog.show();
        if (dialog.getWindow() != null) dialog.getWindow().setLayout(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT);
        current.setMediaItems(items);
        current.prepare();
        current.play();
    }
    private void closePreview() { if (preview != null) preview.dismiss(); }

    JSONObject export(JSONObject args) throws Exception {
        if (closed) throw new IOException("Reopen Polymath to export video");
        if (transformer != null) throw new IOException("A video export is already running");
        closePreview();
        JSONArray clips = args.getJSONArray("clips");
        List<MediaItem> inputs = mediaItems(clips);
        File directory = owned(args.getString("workDir"));
        if (!directory.isDirectory() || !directory.getName().startsWith(".polymath-video-"))
            throw new IOException("Invalid private export workspace");
        File output = new File(directory, "render.mp4");
        if (output.exists()) throw new IOException("Export staging file already exists");
        int width = args.getInt("width"), height = args.getInt("height");
        if (width < 2 || height < 2 || width > 3840 || height > 3840 || width % 2 != 0 || height % 2 != 0)
            throw new IOException("Invalid export dimensions");
        List<EditedMediaItem> edited = new ArrayList<>();
        for (int i = 0; i < inputs.size(); i++) edited.add(new EditedMediaItem.Builder(inputs.get(i))
            .setRemoveAudio(args.optBoolean("mute", false) || !clips.getJSONObject(i).optBoolean("audio", true))
            .setEffects(new Effects(Collections.emptyList(), Collections.singletonList(
                Presentation.createForWidthAndHeight(width, height, Presentation.LAYOUT_SCALE_TO_FIT))))
            .build());
        Composition composition = new Composition.Builder(new EditedMediaItemSequence.Builder(edited).experimentalSetForceAudioTrack(!args.optBoolean("mute", false)).build())
            .setHdrMode(Composition.HDR_MODE_TONE_MAP_HDR_TO_SDR_USING_OPEN_GL).build();
        final long generation = ++exportGeneration;
        // Keep display orientation in the pixels rather than a rotated landscape stream.
        Transformer next = new Transformer.Builder(activity).setUsePlatformDiagnostics(false).setPortraitEncodingEnabled(true)
            .setVideoMimeType(MimeTypes.VIDEO_H264)
            .setAudioMimeType(MimeTypes.AUDIO_AAC).addListener(new Transformer.Listener() {
                @Override public void onCompleted(Composition unused, ExportResult result) {
                    if (generation != exportGeneration || transformer == null) return;
                    finishExport("done", null);
                }
                @Override public void onError(Composition unused, ExportResult result, ExportException error) {
                    if (generation != exportGeneration || transformer == null) return;
                    finishExport("error", "The device could not export this cut: " + error.getErrorCodeName());
                }
            }).build();
        exportDirectory = directory; exportFile = output; transformer = next;
        exportStarted = android.os.SystemClock.elapsedRealtime();
        try {
            writeStatus("encoding", 0, null);
            next.start(composition, output.getPath());
            handler.post(progress);
        } catch (Exception error) {
            next.cancel(); finishExport("error", error.getMessage()); throw error;
        }
        return new JSONObject().put("status", new File(directory, "status.json").getPath());
    }
    private final Runnable progress = new Runnable() {
        @Override public void run() {
            if (transformer == null) return;
            if (new File(exportDirectory, "cancel").exists() || android.os.SystemClock.elapsedRealtime() - exportStarted > 7200000) {
                cancelExport("Export cancelled"); return;
            }
            if (exportFile != null && exportFile.length() > 512L * 1024 * 1024) {
                cancelExport("Output exceeded the 512 MB device export limit; choose a lower resolution"); return;
            }
            try {
                ProgressHolder holder = new ProgressHolder();
                int state = transformer.getProgress(holder);
                writeStatus("encoding", state == Transformer.PROGRESS_STATE_AVAILABLE ? holder.progress / 100.0 : 0, null);
            } catch (Exception error) { cancelExport("Could not track export progress"); return; }
            handler.postDelayed(this, 200);
        }
    };
    private void writeStatus(String state, double fraction, String error) throws Exception {
        JSONObject value = new JSONObject().put("state", state).put("progress", fraction);
        if (error != null) value.put("error", error);
        File destination = new File(exportDirectory, "status.json"), temporary = new File(exportDirectory, "status.tmp");
        try (FileOutputStream out = new FileOutputStream(temporary)) { out.write(value.toString().getBytes(StandardCharsets.UTF_8)); }
        Files.move(temporary.toPath(), destination.toPath(), StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
    }
    private void finishExport(String state, String error) {
        handler.removeCallbacks(progress);
        if (!state.equals("done") && exportFile != null) exportFile.delete();
        try { if (exportDirectory != null) writeStatus(state, state.equals("done") ? 1 : 0, error); }
        catch (Exception ignored) { /* Rust's bounded status timeout reports failure. */ }
        transformer = null; exportDirectory = null; exportFile = null;
    }
    private void cancelExport(String reason) {
        Transformer active = transformer;
        if (active != null) { ++exportGeneration; active.cancel(); finishExport("cancelled", reason); }
    }
    void pause() {
        if (player != null) player.pause();
        cancelExport("Export stopped because Polymath left the foreground. Keep the app open while exporting.");
    }
    void close() { closed = true; closePreview(); cancelExport("Polymath closed"); handler.removeCallbacksAndMessages(null); }
}
