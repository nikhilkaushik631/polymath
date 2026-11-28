//! Synthetic streaming/cancellation probe; emits metrics, never audio or voice tensors.
use anyhow::{Context, Result, ensure};
use polymath_pocket_voice::{Engine, SAMPLE_RATE};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

fn main() -> Result<()> {
    let directory = std::env::args_os()
        .nth(1)
        .context("Pass an existing Pocket asset directory")?;
    let loading = Instant::now();
    let engine = Engine::load(directory)?;
    let load_seconds = loading.elapsed().as_secs_f64();
    let cancel = AtomicBool::new(false);
    let started = Instant::now();
    let mut first_pcm = None;
    let mut samples = 0usize;
    let mut chunks = 0usize;
    let mut energy = 0.0f64;
    engine.generate(
        "The afternoon train arrived beside a quiet garden.",
        &cancel,
        &mut |pcm| {
            first_pcm.get_or_insert_with(|| started.elapsed().as_secs_f64());
            samples += pcm.len();
            chunks += 1;
            energy += pcm
                .iter()
                .map(|sample| f64::from(*sample).powi(2))
                .sum::<f64>();
            Ok(())
        },
    )?;
    let generate_seconds = started.elapsed().as_secs_f64();
    ensure!(
        samples > SAMPLE_RATE as usize / 10 && energy > 0.0,
        "No audible synthetic PCM"
    );
    let cancelled_at = Instant::now();
    let mut cancellation_chunks = 0usize;
    engine.generate(
        "This sentence checks that stopping the reading voice does not leave the worker blocked.",
        &cancel,
        &mut |_| {
            cancellation_chunks += 1;
            cancel.store(true, Ordering::Release);
            Ok(())
        },
    )?;
    ensure!(
        cancellation_chunks == 1,
        "Cancellation delivered extra PCM callbacks"
    );
    let cancellation_seconds = cancelled_at.elapsed().as_secs_f64();
    cancel.store(false, Ordering::Release);
    let mut recovery_samples = 0usize;
    engine.generate("Reading can continue after a stop.", &cancel, &mut |pcm| {
        recovery_samples += pcm.len();
        Ok(())
    })?;
    ensure!(recovery_samples > 0, "No PCM after cancellation");
    println!(
        "{}",
        serde_json::json!({
            "sample_rate": SAMPLE_RATE,
            "load_seconds": load_seconds,
            "first_pcm_seconds": first_pcm,
            "generate_seconds": generate_seconds,
            "audio_seconds": samples as f64 / f64::from(SAMPLE_RATE),
            "chunks": chunks,
            "rms": (energy / samples as f64).sqrt(),
            "cancellation_seconds": cancellation_seconds,
            "cancellation_callbacks": cancellation_chunks,
            "recovery_samples": recovery_samples,
            "scope": "Synthetic CPU PCM only; no device playback or voice-likeness acceptance"
        })
    );
    Ok(())
}
