//! Polymath's existing chrome contract expressed in GPUI units.
//!
//! These values style application chrome only. Document, image, slide and
//! whiteboard canvases keep their own content colors and coordinate systems.
use gpui::{Hsla, Pixels, px, rgb};

pub const UI_SCALE: f32 = 1.25;
pub const BODY_SIZE: f32 = 13.5;
pub const CAPTION_SIZE: f32 = 11.5;
pub const SECTION_SIZE: f32 = 19.0;
pub const TITLE_SIZE: f32 = 30.0;
pub const CONTROL_HEIGHT: f32 = 34.0;
pub const SIDEBAR_WIDTH: f32 = 184.0;
pub const SETTINGS_WIDTH: f32 = 640.0;

/// Scale chrome once, independently of macOS display backing scale.
pub fn scaled(value: f32) -> Pixels {
    px(value * UI_SCALE)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkspaceAccent {
    Home,
    Reader,
    Tools,
    Writer,
    Sheets,
    Slides,
    Images,
    Video,
    Compress,
    Whiteboard,
}

impl WorkspaceAccent {
    /// Mirrors the existing workspace palette without depending on egui.
    fn color(self, dark: bool) -> Hsla {
        let (light, night) = match self {
            Self::Home => (0x1d1d1d, 0xebebeb),
            Self::Reader | Self::Tools => (0x2a5f7e, 0x87bcda),
            Self::Writer => (0x2c6971, 0x89cccf),
            Self::Sheets => (0x2d6f49, 0x87d1a2),
            Self::Slides => (0xa15540, 0xe9a18b),
            Self::Images => (0x8e6831, 0xe0c080),
            Self::Video => (0x964740, 0xec8f81),
            Self::Compress => (0x36676d, 0x8bcdcf),
            Self::Whiteboard => (0x785232, 0xdeb27e),
        };
        rgb(if dark { night } else { light }).into()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    pub canvas: Hsla,
    pub surface: Hsla,
    pub ink: Hsla,
    pub muted: Hsla,
    pub line: Hsla,
    pub hover: Hsla,
    pub accent: Hsla,
    pub accent_ink: Hsla,
    pub danger: Hsla,
}

impl Palette {
    pub fn new(dark: bool, workspace: WorkspaceAccent) -> Self {
        if dark {
            Self {
                dark,
                canvas: rgb(0x161616).into(),
                surface: rgb(0x232323).into(),
                ink: rgb(0xf0f0f0).into(),
                muted: rgb(0xacacac).into(),
                line: rgb(0x3e3e3e).into(),
                hover: rgb(0x313131).into(),
                accent: workspace.color(true),
                accent_ink: rgb(0x161616).into(),
                danger: rgb(0xf0a099).into(),
            }
        } else {
            Self {
                dark,
                canvas: rgb(0xfafafa).into(),
                surface: rgb(0xffffff).into(),
                ink: rgb(0x191919).into(),
                muted: rgb(0x666666).into(),
                line: rgb(0xdadada).into(),
                hover: rgb(0xededed).into(),
                accent: workspace.color(false),
                accent_ink: rgb(0xffffff).into(),
                danger: rgb(0xa53630).into(),
            }
        }
    }
}
