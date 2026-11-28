//! Local CPU Pocket inference using the existing Raphael model and cached voice state.
#![forbid(unsafe_code)]

mod config;
mod defaults;
mod download;
mod model;
mod rng;
mod text;
mod tokenizer;
mod weights;

use anyhow::{Context, Result, ensure};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

pub const SAMPLE_RATE: u32 = 24_000;
pub const PLAYBACK_RATE: f32 = 0.85;
type Cpu = xn::Unquantized<f32, xn::CpuDevice>;

/// Create and use this engine on a synthesis worker, never on the UI thread.
/// Asset provisioning and Android audio focus belong to the host.
pub struct Engine {
    model: model::TtsModel<Cpu>,
    voice: model::VoiceState<Cpu>,
}

impl Engine {
    /// Load model.safetensors, tokenizer.model and voice.safetensors from one
    /// private local directory. No network or fallback voice is available.
    pub fn load(directory: impl AsRef<Path>) -> Result<Self> {
        let directory = directory
            .as_ref()
            .canonicalize()
            .context("Pocket assets unavailable")?;
        let asset = |name: &str| -> Result<String> {
            let path = directory
                .join(name)
                .canonicalize()
                .with_context(|| format!("Missing Pocket asset: {name}"))?;
            ensure!(
                path.is_file() && path.starts_with(&directory),
                "Pocket asset must be a file inside its directory: {name}"
            );
            Ok(path
                .to_str()
                .context("Pocket asset path is not UTF-8")?
                .to_owned())
        };
        let mut config = config::Config::parse(include_str!("../english_18m.yaml"))?;
        config.weights_path = Some(asset("model.safetensors")?);
        config.weights_path_without_voice_cloning = None;
        config.flow_lm.lookup_table.tokenizer_path = asset("tokenizer.model")?;
        let voice_path = asset("voice.safetensors")?;
        let model = model::TtsModel::<Cpu>::load(
            config,
            config::Origin::Language("english_18m_2026-10".to_owned()),
            &model::LoadOptions::default(),
        )?;
        ensure!(
            model.sample_rate() == SAMPLE_RATE as usize,
            "Unexpected Pocket sample rate"
        );
        let voice = model.get_state_for_audio_prompt(&voice_path, false)?;
        Ok(Self { model, voice })
    }

    /// Stream mono f32 PCM at 24 kHz with bounded decoder backpressure.
    /// Cancellation returns normally; callback errors stop inference and propagate.
    /// Apply pitch-preserving 0.85x playback separately; do not lower sample rate.
    pub fn generate(
        &self,
        text: &str,
        cancelled: &AtomicBool,
        on_chunk: &mut (dyn FnMut(&[f32]) -> Result<()> + Send),
    ) -> Result<()> {
        if cancelled.load(Ordering::Acquire) || text.trim().is_empty() {
            return Ok(());
        }
        ensure!(text.len() <= 128 * 1024, "Reading request exceeds 128 KiB");
        let result = self.model.generate_audio_stream(
            &self.voice,
            text,
            defaults::MAX_TOKEN_PER_CHUNK,
            None,
            cancelled,
            &mut |pcm| {
                ensure!(
                    !cancelled.load(Ordering::Acquire),
                    "Pocket request cancelled"
                );
                ensure!(
                    pcm.iter().all(|sample| sample.is_finite()),
                    "Pocket produced non-finite PCM"
                );
                on_chunk(pcm)
            },
        );
        if cancelled.load(Ordering::Acquire) {
            Ok(())
        } else {
            result
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn configuration_preserves_finalized_english_model_parameters() {
        let config = crate::config::Config::parse(include_str!("../english_18m.yaml"))
            .expect("English config");
        assert_eq!(config.mimi.sample_rate, 24_000);
        assert_eq!(config.default_temperature, 0.3);
        assert_eq!(config.default_eos_threshold, -1.0);
        assert_eq!(config.flow_lm.transformer.num_layers, 8);
        assert_eq!(crate::defaults::MAX_TOKEN_PER_CHUNK, 50);
        config.to_ptts(1, -1.0).expect("compatible ptts config");
    }

    #[test]
    fn network_paths_are_rejected_without_loading_assets() {
        for path in [
            "hf://kyutai/pocket-tts/model.safetensors",
            "https://example.com/model",
            "http://localhost/model",
        ] {
            assert!(crate::download::download_if_necessary(path).is_err());
        }
    }
}
