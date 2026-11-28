package app.polymath;

import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioTrack;
import android.media.PlaybackParams;
import org.json.JSONObject;
import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;

/** One private, bounded PCM queue. No model, text or audio leaves the device. */
final class PocketAudio implements Runnable {
    private final File directory;
    private final Runnable completion;
    private volatile String stopped;
    PocketAudio(File directory, Runnable completion) {
        this.directory = directory;
        this.completion = completion;
    }
    void cancel(String reason) { stopped = reason; }
    private void check() throws IOException {
        if (stopped != null) throw new IOException(stopped);
        if (new File(directory, "cancel").exists()) throw new IOException("Speech cancelled");
    }
    private void status(String state, String reason) throws Exception {
        File temporary = new File(directory, "status.tmp");
        Files.write(temporary.toPath(), new JSONObject().put("state", state).put("reason", reason).toString().getBytes(StandardCharsets.UTF_8));
        Files.move(temporary.toPath(), new File(directory, "status.json").toPath(), StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
    }
    @Override public void run() {
        AudioTrack track = null;
        boolean finished = false;
        try {
            check();
            int minimum = AudioTrack.getMinBufferSize(24000, AudioFormat.CHANNEL_OUT_MONO, AudioFormat.ENCODING_PCM_16BIT);
            if (minimum <= 0 || minimum > 192000) throw new IOException("Android cannot play 24 kHz speech");
            track = new AudioTrack.Builder()
                .setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA).setContentType(AudioAttributes.CONTENT_TYPE_SPEECH).build())
                .setAudioFormat(new AudioFormat.Builder().setSampleRate(24000).setChannelMask(AudioFormat.CHANNEL_OUT_MONO).setEncoding(AudioFormat.ENCODING_PCM_16BIT).build())
                .setBufferSizeInBytes(Math.max(minimum, 4800))
                .setTransferMode(AudioTrack.MODE_STREAM).build();
            if (track.getState() != AudioTrack.STATE_INITIALIZED) throw new IOException("Android audio output is unavailable");
            // Android's time stretcher keeps the approved voice pitch at its slower pace.
            track.setPlaybackParams(new PlaybackParams().setSpeed(0.85f).setPitch(1.0f).setAudioFallbackMode(PlaybackParams.AUDIO_FALLBACK_MODE_FAIL));
            track.play();
            status("ready", "");
            long sequence = 0, frames = 0;
            long lastProgress = System.nanoTime();
            while (true) {
                check();
                File chunk = new File(directory, (sequence % 4) + ".pcm");
                if (!chunk.exists()) {
                    File end = new File(directory, "finish");
                    if (end.exists()) {
                        if (end.length() > 32) throw new IOException("Invalid speech completion");
                        long count = Long.parseLong(new String(Files.readAllBytes(end.toPath()), StandardCharsets.US_ASCII));
                        if (count == sequence) break;
                        if (count < sequence) throw new IOException("Invalid speech sequence");
                    }
                    // Inference may take time on a small phone. Cancellation stays responsive.
                    if (System.nanoTime() - lastProgress > 300_000_000_000L) throw new IOException("Speech generation stopped responding");
                    Thread.sleep(20);
                    continue;
                }
                long size = chunk.length();
                if (size <= 0 || size > 9600 || size % 2 != 0) throw new IOException("Invalid speech audio chunk");
                byte[] bytes = Files.readAllBytes(chunk.toPath());
                int offset = 0;
                long writeProgress = System.nanoTime();
                while (offset < bytes.length) {
                    check();
                    int written = track.write(bytes, offset, bytes.length - offset, AudioTrack.WRITE_NON_BLOCKING);
                    if (written < 0) throw new IOException("Android audio output disconnected (" + written + ")");
                    if (written == 0) {
                        if (System.nanoTime() - writeProgress > 10_000_000_000L) throw new IOException("Android audio output stopped responding");
                        Thread.sleep(10);
                    } else { offset += written; writeProgress = System.nanoTime(); }
                }
                frames += bytes.length / 2;
                Files.delete(chunk.toPath());
                sequence++;
                lastProgress = System.nanoTime();
            }
            long drain = System.nanoTime();
            // MODE_STREAM may wait for a full start threshold after an underrun.
            // Supply bounded silence, but wait only for the original speech frames.
            byte[] silence = new byte[Math.max(minimum, 4800)];
            int padded = 0;
            while (padded < silence.length && (track.getPlaybackHeadPosition() & 0xffffffffL) < frames) {
                check();
                int written = track.write(silence, padded, silence.length - padded, AudioTrack.WRITE_NON_BLOCKING);
                if (written < 0) throw new IOException("Android audio output disconnected (" + written + ")");
                padded += written;
                if (System.nanoTime() - drain > 10_000_000_000L) throw new IOException("Android audio did not finish playback");
                if (written == 0) Thread.sleep(10);
            }
            while ((track.getPlaybackHeadPosition() & 0xffffffffL) < frames) {
                check();
                if (System.nanoTime() - drain > 10_000_000_000L) throw new IOException("Android audio did not drain");
                Thread.sleep(20);
            }
            finished = true;
        } catch (Exception error) {
            try { status("error", error.getMessage() == null ? "Android audio failed" : error.getMessage()); }
            catch (Exception ignored) { new File(directory, "status.json").delete(); }
        } finally {
            if (track != null) {
                try { track.pause(); track.flush(); } catch (Exception ignored) { }
                track.release();
            }
            // Keep only a tiny terminal status until Rust observes it. Startup
            // removes abandoned sessions from a process killed by Android.
            File[] leftovers = directory.listFiles((dir, name) -> !name.equals("status.json"));
            if (leftovers != null) for (File file : leftovers) file.delete();
            completion.run();
            if (finished) try { status("finished", ""); } catch (Exception ignored) { }
        }
    }
}
