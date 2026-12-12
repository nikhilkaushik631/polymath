use icon_core::{EntrySpec, Options, Raster, Route, Scene, TextSource};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc};
pub type Result<T> = icon_core::Result<T>;
pub type Cancellation = Arc<dyn Fn() -> bool + Send + Sync>;
pub(crate) fn error(c: &str, m: &str) -> icon_core::Error {
    icon_core::Error {
        class: c.into(),
        message: m.into(),
    }
}
pub(crate) fn check(c: &dyn Fn() -> bool) -> Result<()> {
    if c() {
        Err(error("cancelled", "Icon operation cancelled."))
    } else {
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ticket {
    pub instance: u64,
    pub revision: u64,
    pub generation: u64,
}
#[derive(Clone, Debug)]
pub struct Executables {
    pub icon: PathBuf,
    pub text: PathBuf,
}
pub enum NativeSource {
    Encoded(Vec<u8>),
    Raster(Raster),
    Svg(String),
    Text(TextSource),
    Scene(Scene),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "camelCase",
    deny_unknown_fields
)]
pub enum PreviewTarget {
    Entry(usize),
    IcoFrame(u16),
    Appearance(u16),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportFormat {
    Ico,
    Package,
    Manifest,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PreparedMetadata {
    pub route: Route,
    pub options: Options,
    pub entries: Vec<EntrySpec>,
    pub manifest: Option<String>,
    pub snippet: Option<String>,
    pub notes: Vec<String>,
    pub recipe_sha256: String,
}
#[derive(Clone)]
pub struct Snapshot {
    pub(crate) scene: Scene,
    pub(crate) route: Route,
    pub(crate) options: Options,
    pub(crate) digest: String,
}
impl Snapshot {
    pub fn scene(&self) -> &Scene {
        &self.scene
    }
    pub fn route(&self) -> Route {
        self.route
    }
    pub fn options(&self) -> &Options {
        &self.options
    }
    pub fn digest(&self) -> &str {
        &self.digest
    }
}
#[derive(Clone, Debug)]
pub struct Metrics {
    pub child_pid: u32,
    pub peak_sampled_rss: u64,
    pub memory_samples: u64,
    pub elapsed: std::time::Duration,
    pub child_reaped: bool,
}
pub struct PreparedResult {
    pub snapshot: Snapshot,
    pub metadata: PreparedMetadata,
    pub preview: Raster,
    pub metrics: Vec<Metrics>,
}
pub struct PreviewResult {
    pub preview: Raster,
    pub metrics: Metrics,
}
pub struct ExportResult<W> {
    pub output: W,
    pub bytes: usize,
    pub sha256: String,
    pub metrics: Metrics,
}
pub(crate) struct NoText;
impl icon_core::TextRasterizer for NoText {
    fn rasterize(
        &self,
        _: &TextSource,
        _: &dyn icon_core::Control,
    ) -> Result<icon_core::GlyphRaster> {
        Err(error(
            "text-renderer",
            "Native text must be supplied by the completed owned helper phase.",
        ))
    }
}
pub(crate) fn describe(route: Route, scene: &Scene, options: &Options) -> Result<PreparedMetadata> {
    let p = icon_core::prepare_scene(route, scene.clone(), options.clone(), &|| false)?;
    Ok(PreparedMetadata {
        route,
        options: options.clone(),
        entries: p.entries().to_vec(),
        manifest: p.manifest,
        snippet: p.snippet,
        notes: p.notes,
        recipe_sha256: recipe_digest(route, scene, options)?,
    })
}
pub(crate) fn recipe_digest(route: Route, scene: &Scene, options: &Options) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"Polymath icon scene v1\0");
    let json = serde_json::to_vec(&(route, scene.info(), options))
        .map_err(|_| error("request", "Could not encode the icon recipe."))?;
    h.update((json.len() as u64).to_le_bytes());
    h.update(json);
    h.update(&scene.raster().rgba);
    Ok(format!("{:x}", h.finalize()))
}
