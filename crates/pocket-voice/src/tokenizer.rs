//! SentencePiece-only variant of the upstream tokenizer; no JSON tokenizer or Hub.
use anyhow::{Context, Result, ensure};
use std::sync::Arc;

pub struct Tokenizer(sentencepiece::SentencePieceProcessor);

impl Tokenizer {
    pub fn load(n_bins: usize, path: &str, kind: &str) -> Result<Self> {
        ensure!(
            kind == "sentencepiece",
            "Only the finalized SentencePiece tokenizer is supported"
        );
        let local = crate::download::download_if_necessary(path)?;
        let tokenizer = sentencepiece::SentencePieceProcessor::open(&local)
            .context("Cannot load Pocket SentencePiece tokenizer")?;
        ensure!(
            tokenizer.len() == n_bins,
            "Pocket tokenizer vocabulary does not match the model"
        );
        Ok(Self(tokenizer))
    }
    pub fn encode(&self, text: &str) -> Result<Vec<u32>> {
        Ok(self
            .0
            .encode(text)?
            .into_iter()
            .map(|piece| piece.id)
            .collect())
    }
    pub fn decode(&self, ids: &[u32]) -> Result<String> {
        Ok(self.0.decode_piece_ids(ids)?)
    }
}

pub struct SharedTokenizer(pub Arc<Tokenizer>);
impl ptts::Tokenizer for SharedTokenizer {
    fn encode(&self, text: &str) -> xn::Result<Vec<u32>> {
        self.0
            .encode(text)
            .map_err(|error| xn::Error::msg(format!("{error:#}")))
    }
    fn decode(&self, ids: &[u32]) -> xn::Result<String> {
        self.0
            .decode(ids)
            .map_err(|error| xn::Error::msg(format!("{error:#}")))
    }
}
