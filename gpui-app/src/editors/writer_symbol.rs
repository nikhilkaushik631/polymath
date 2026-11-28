//! Original Writer Symbol/Special Characters window; font coverage comes from the document engine.
use super::{EditorView, Engine, writer_controls::WriterPopup};
use crate::{
    components::{ButtonVariant, button},
    editors::input::{Changed, Submitted, TextInput},
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct RecentSymbol {
    pub ch: String,
    pub font: String,
}

/// How many recent symbols are kept.
pub const RECENT_SYMBOLS: usize = 20;

pub const SUBSETS: &[(&str, u32, u32)] = &[
    ("Basic Latin", 0x0020, 0x007F),
    ("Latin-1 Supplement", 0x0080, 0x00FF),
    ("Latin Extended-A", 0x0100, 0x017F),
    ("Latin Extended-B", 0x0180, 0x024F),
    ("IPA Extensions", 0x0250, 0x02AF),
    ("Spacing Modifier Letters", 0x02B0, 0x02FF),
    ("Combining Diacritical Marks", 0x0300, 0x036F),
    ("Greek and Coptic", 0x0370, 0x03FF),
    ("Cyrillic", 0x0400, 0x052F),
    ("Armenian", 0x0530, 0x058F),
    ("Hebrew", 0x0590, 0x05FF),
    ("Arabic", 0x0600, 0x06FF),
    ("Devanagari", 0x0900, 0x097F),
    ("Thai", 0x0E00, 0x0E7F),
    ("Georgian", 0x10A0, 0x10FF),
    ("Hangul Jamo", 0x1100, 0x11FF),
    ("Phonetic Extensions", 0x1D00, 0x1DBF),
    ("Latin Extended Additional", 0x1E00, 0x1EFF),
    ("Greek Extended", 0x1F00, 0x1FFF),
    ("General Punctuation", 0x2000, 0x206F),
    ("Superscripts and Subscripts", 0x2070, 0x209F),
    ("Currency Symbols", 0x20A0, 0x20CF),
    ("Letterlike Symbols", 0x2100, 0x214F),
    ("Number Forms", 0x2150, 0x218F),
    ("Arrows", 0x2190, 0x21FF),
    ("Mathematical Operators", 0x2200, 0x22FF),
    ("Miscellaneous Technical", 0x2300, 0x23FF),
    ("Enclosed Alphanumerics", 0x2460, 0x24FF),
    ("Box Drawing", 0x2500, 0x257F),
    ("Block Elements", 0x2580, 0x259F),
    ("Geometric Shapes", 0x25A0, 0x25FF),
    ("Miscellaneous Symbols", 0x2600, 0x26FF),
    ("Dingbats", 0x2700, 0x27BF),
    ("Supplemental Arrows", 0x27F0, 0x27FF),
    ("Braille Patterns", 0x2800, 0x28FF),
    ("Supplemental Mathematical Operators", 0x2A00, 0x2AFF),
    ("CJK Symbols and Punctuation", 0x3000, 0x303F),
    ("Hiragana", 0x3040, 0x309F),
    ("Katakana", 0x30A0, 0x30FF),
    ("CJK Unified Ideographs", 0x4E00, 0x9FFF),
    ("Hangul Syllables", 0xAC00, 0xD7AF),
    ("Private Use Area", 0xE000, 0xF8FF),
    ("Alphabetic Presentation Forms", 0xFB00, 0xFB4F),
    ("Halfwidth and Fullwidth Forms", 0xFF00, 0xFFEF),
    ("Specials", 0xFFF0, 0xFFFF),
    ("Mathematical Alphanumeric Symbols", 0x1D400, 0x1D7FF),
    ("Emoji and Pictographs", 0x1F300, 0x1FAFF),
];

/// The subset a character belongs to.
pub fn subset_of(c: char) -> Option<&'static str> {
    let cp = c as u32;
    SUBSETS
        .iter()
        .find(|(_, a, b)| (*a..=*b).contains(&cp))
        .map(|(n, _, _)| *n)
}

/// Special Characters: (name, character, the command that inserts it, when there is one).
pub const SPECIAL: &[(&str, char, Option<&str>)] = &[
    ("Em Dash", '\u{2014}', None),
    ("En Dash", '\u{2013}', None),
    ("Nonbreaking Hyphen", '\u{2011}', Some("text.nbHyphen")),
    ("Optional Hyphen", '\u{00AD}', Some("text.optionalHyphen")),
    ("Em Space", '\u{2003}', None),
    ("En Space", '\u{2002}', None),
    ("1/4 Em Space", '\u{2005}', None),
    ("Nonbreaking Space", '\u{00A0}', Some("text.nbsp")),
    ("Copyright", '\u{00A9}', None),
    ("Registered", '\u{00AE}', None),
    ("Trademark", '\u{2122}', None),
    ("Section Mark", '\u{00A7}', None),
    ("Paragraph Mark", '\u{00B6}', None),
    ("Ellipsis", '\u{2026}', None),
    ("Single Opening Quote", '\u{2018}', None),
    ("Single Closing Quote", '\u{2019}', None),
    ("Double Opening Quote", '\u{201C}', None),
    ("Double Closing Quote", '\u{201D}', None),
    ("No-Width Optional Break", '\u{200B}', None),
    ("No-Width Non Break", '\u{2060}', None),
];

/// The Symbol dialog: the Symbols tab (a font's characters by Unicode subset) and the Special
/// Characters tab.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SymbolForm {
    /// 0 Symbols, 1 Special Characters.
    pub tab: u8,
    /// The chosen font; empty = (normal text), the text's own font.
    pub font: String,
    pub selected: Option<char>,
    /// Character code, hexadecimal Unicode.
    pub code: String,
    /// Selected row on the Special Characters tab.
    pub special: usize,
    /// The caret's font: what (normal text) shows.
    pub text_font: String,
    /// The characters the shown font has, sorted.
    #[serde(skip)]
    chars: Vec<char>,
    /// The font `chars` was read from.
    #[serde(skip)]
    chars_of: Option<String>,
    /// Scroll the grid to this row on the next frame.
    #[serde(skip)]
    scroll_to: Option<usize>,
}

/// Grid geometry.
const GRID_COLS: usize = 16;
const CELL: f32 = 30.0;
const GRID_ROWS: usize = 8;

impl SymbolForm {
    pub fn new(
        session: &wordcraft_engine::Session,
        recent: Option<RecentSymbol>,
        tab: u8,
    ) -> SymbolForm {
        let text_font = session
            .doc
            .para_at(&session.sel.focus)
            .map(|p| {
                session
                    .doc
                    .styles
                    .resolve_char(p.props.style.as_deref(), &session.typing_props())
                    .font
            })
            .unwrap_or_else(|| wordcraft_engine::doc::styles::BODY_FONT.to_string());
        let font = recent.as_ref().map(|r| r.font.clone()).unwrap_or_default();
        let selected = recent.and_then(|r| r.ch.chars().next());
        let mut f = SymbolForm {
            tab,
            font,
            selected,
            code: String::new(),
            special: 0,
            text_font,
            chars: Vec::new(),
            chars_of: None,
            scroll_to: None,
        };
        f.sync_code();
        f
    }

    /// The font the grid shows: the chosen one, or the text's.
    pub fn shown_font(&self) -> &str {
        if self.font.is_empty() {
            &self.text_font
        } else {
            &self.font
        }
    }

    /// Read the shown font's characters when it changed.
    fn load(&mut self) {
        let family = self.shown_font().to_string();
        if self.chars_of.as_deref() == Some(family.as_str()) {
            return;
        }
        // The face the document's text would use (with Word's font substitutes).
        let face = wordcraft_fonts::word::resolve(&family, false, false)
            .face
            .get();
        self.chars = face
            .chars()
            .into_iter()
            .map(|(c, _)| c)
            .filter(|c| !c.is_control() && !(0xD800..=0xDFFF).contains(&(*c as u32)))
            .collect();
        self.chars_of = Some(family);
        // Keep the selection when the new font has it; otherwise its first character.
        if self
            .selected
            .is_none_or(|c| self.chars.binary_search(&c).is_err())
        {
            self.selected = self
                .chars
                .iter()
                .copied()
                .find(|c| *c > ' ')
                .or(self.chars.first().copied());
        }
        self.sync_code();
        self.scroll_to = self.selected.and_then(|c| self.row_of(c));
    }

    fn row_of(&self, c: char) -> Option<usize> {
        self.chars.binary_search(&c).ok().map(|i| i / GRID_COLS)
    }

    fn sync_code(&mut self) {
        self.code = self
            .selected
            .map(|c| format!("{:04X}", c as u32))
            .unwrap_or_default();
    }

    /// Select by typed character code (hex): the character, when the font has it.
    pub fn select_code(&mut self, code: &str) -> bool {
        let cp = u32::from_str_radix(
            code.trim()
                .trim_start_matches("U+")
                .trim_start_matches("u+"),
            16,
        )
        .ok();
        let Some(c) = cp.and_then(char::from_u32) else {
            return false;
        };
        if self.chars.binary_search(&c).is_err() {
            return false;
        }
        self.selected = Some(c);
        self.scroll_to = self.row_of(c);
        true
    }

    /// Jump to a Unicode subset: its first character in this font.
    pub fn jump_to(&mut self, subset: &str) {
        let Some((_, a, b)) = SUBSETS.iter().find(|(n, _, _)| *n == subset) else {
            return;
        };
        let i = self.chars.partition_point(|c| (*c as u32) < *a);
        if let Some(c) = self.chars.get(i).filter(|c| (**c as u32) <= *b) {
            self.selected = Some(*c);
            self.sync_code();
            self.scroll_to = Some(i / GRID_COLS);
        }
    }

    /// The `insert.symbol` parameters for the selection.
    pub fn params(&self) -> Option<Value> {
        let c = self.selected?;
        Some(if self.font.is_empty() {
            json!({"char": c.to_string()})
        } else {
            json!({"char": c.to_string(), "font": self.font})
        })
    }
}

pub(super) struct SymbolDialog {
    form: SymbolForm,
    code: Entity<TextInput>,
    scroll: UniformListScrollHandle,
    menu: Option<bool>, // true: font, false: subset
    error: String,
}
impl SymbolDialog {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        self.code.update(cx, |input, cx| input.set_dark(dark, cx));
    }
    fn refresh(&mut self, cx: &mut App) {
        self.form.load();
        self.form.sync_code();
        self.code
            .update(cx, |input, cx| input.set_text(&self.form.code, cx));
        self.scroll_selection();
    }
    fn scroll_selection(&mut self) {
        if let Some(row) = self.form.scroll_to.take() {
            self.scroll
                .scroll_to_item(row.saturating_sub(1), ScrollStrategy::Top);
        }
    }
}

/// Paint the exact font face used by Writer, including its Word-compatible substitutions.
fn glyph(family: String, ch: char, ink: Hsla) -> impl IntoElement {
    canvas(
        move |_, _, _| (),
        move |bounds, _, window, _| {
            let face = wordcraft_fonts::word::resolve(&family, false, false)
                .face
                .get();
            let gid = face.glyph_for(ch);
            let outline = wordcraft_fonts::FontDb::global().outline(&face, gid);
            let factor = f64::from(f32::from(scaled(16.))) / face.units_per_em();
            let (asc, desc) = face.vertical_metrics();
            let x = f64::from(f32::from(bounds.center().x)) - face.advance(gid) * factor / 2.;
            let y = f64::from(f32::from(bounds.center().y)) + (asc - desc) * factor / 2.;
            let map = |p: kurbo::Point| {
                point(px((x + p.x * factor) as f32), px((y + p.y * factor) as f32))
            };
            let mut path = PathBuilder::fill();
            for element in outline.elements() {
                match *element {
                    kurbo::PathEl::MoveTo(p) => path.move_to(map(p)),
                    kurbo::PathEl::LineTo(p) => path.line_to(map(p)),
                    kurbo::PathEl::QuadTo(a, b) => path.curve_to(map(b), map(a)),
                    kurbo::PathEl::CurveTo(a, b, c) => path.cubic_bezier_to(map(c), map(a), map(b)),
                    kurbo::PathEl::ClosePath => path.close(),
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        },
    )
    .size_full()
}

impl EditorView {
    pub(super) fn writer_open_symbol(
        &mut self,
        tab: u8,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Engine::Writer(editor) = &self.engine else {
            return;
        };
        let mut form = SymbolForm::new(
            &editor.session,
            self.writer_recent_symbols.first().cloned(),
            tab,
        );
        form.load();
        let code = cx.new(|cx| TextInput::new(&form.code, self.dark, cx));
        self.writer_form_subscriptions.clear();
        self.writer_form_subscriptions
            .push(cx.subscribe(&code, |this, input, _: &Changed, cx| {
                let text = input.read(cx).text().to_owned();
                if let Some(WriterPopup::Symbol(dialog)) = &mut this.writer_popup {
                    dialog.form.code = text.clone();
                    dialog.form.select_code(&text);
                    dialog.scroll_selection();
                }
                cx.notify();
            }));
        self.writer_form_subscriptions
            .push(cx.subscribe(&code, |this, _, _: &Submitted, cx| {
                this.writer_insert_symbol(cx)
            }));
        window.focus(&code.focus_handle(cx));
        let mut dialog = SymbolDialog {
            form,
            code,
            scroll: UniformListScrollHandle::new(),
            menu: None,
            error: String::new(),
        };
        dialog.scroll_selection();
        self.writer_popup = Some(WriterPopup::Symbol(dialog));
        cx.notify();
    }
    fn writer_insert_symbol(&mut self, cx: &mut Context<Self>) {
        let Some(WriterPopup::Symbol(dialog)) = &self.writer_popup else {
            return;
        };
        let (command, params, ch, font) = if dialog.form.tab == 1 {
            let Some((_, ch, command)) = SPECIAL.get(dialog.form.special) else {
                return;
            };
            (
                command.unwrap_or("insert.symbol"),
                json!({"char":ch.to_string()}),
                ch.to_string(),
                String::new(),
            )
        } else {
            let Some(params) = dialog.form.params() else {
                return;
            };
            (
                "insert.symbol",
                params,
                dialog.form.selected.map(String::from).unwrap_or_default(),
                dialog.form.font.clone(),
            )
        };
        match self.execute(command, params, cx) {
            Ok(_) => {
                let recent = RecentSymbol { ch, font };
                self.writer_recent_symbols.retain(|item| *item != recent);
                self.writer_recent_symbols.insert(0, recent);
                self.writer_recent_symbols.truncate(RECENT_SYMBOLS);
                if let Some(WriterPopup::Symbol(dialog)) = &mut self.writer_popup {
                    dialog.error.clear();
                }
            }
            Err(error) => {
                if let Some(WriterPopup::Symbol(dialog)) = &mut self.writer_popup {
                    dialog.error = error;
                }
            }
        }
        cx.notify();
    }
    pub(super) fn writer_symbol_body(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(WriterPopup::Symbol(dialog)) = &self.writer_popup else {
            return div().into_any_element();
        };
        let mut body = div().w_full().flex().flex_col().gap(scaled(8.));
        let mut tabs = div().flex().gap(scaled(4.));
        for (index, label) in ["Symbols", "Special Characters"].iter().enumerate() {
            tabs = tabs.child(
                button(
                    ("symbol-tab", index),
                    *label,
                    p,
                    if dialog.form.tab == index as u8 {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(WriterPopup::Symbol(d)) = &mut this.writer_popup {
                        d.form.tab = index as u8;
                        d.menu = None;
                    }
                    cx.notify();
                })),
            );
        }
        body = body.child(tabs);
        if dialog.form.tab == 1 {
            let mut rows = div()
                .id("special-characters")
                .h(scaled(300.))
                .w_full()
                .overflow_y_scroll()
                .flex()
                .flex_col();
            rows = rows.child(
                div()
                    .flex()
                    .justify_between()
                    .child("Character")
                    .child("Shortcut key:"),
            );
            for (index, (label, ch, command)) in SPECIAL.iter().enumerate() {
                let shortcut = match &self.engine {
                    Engine::Writer(editor) => command
                        .and_then(|id| editor.session.registry.get(id))
                        .map(|spec| spec.shortcut)
                        .unwrap_or(""),
                    _ => "",
                };
                rows = rows.child(
                    div()
                        .id(("special-character", index))
                        .flex()
                        .items_center()
                        .w_full()
                        .h(scaled(30.))
                        .flex_shrink_0()
                        .bg(if dialog.form.special == index {
                            p.hover
                        } else {
                            p.surface
                        })
                        .cursor_pointer()
                        .child(div().w(scaled(30.)).h_full().child(glyph(
                            dialog.form.text_font.clone(),
                            *ch,
                            p.ink,
                        )))
                        .child(div().flex_1().child(*label))
                        .child(div().text_color(p.muted).child(shortcut))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                if let Some(WriterPopup::Symbol(d)) = &mut this.writer_popup {
                                    d.form.special = index;
                                }
                                if event.click_count == 2 {
                                    this.writer_insert_symbol(cx);
                                }
                                cx.notify();
                            }),
                        ),
                );
            }
            body = body.child(rows);
        } else {
            let shown = if dialog.form.font.is_empty() {
                "(normal text)"
            } else {
                &dialog.form.font
            };
            let subset = dialog.form.selected.and_then(subset_of).unwrap_or("");
            body = body.child(
                div()
                    .flex()
                    .gap(scaled(8.))
                    .items_center()
                    .flex_wrap()
                    .child("Font:")
                    .child(
                        button(
                            "symbol-font",
                            format!("{shown} ▾"),
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(WriterPopup::Symbol(d)) = &mut this.writer_popup {
                                d.menu = if d.menu == Some(true) {
                                    None
                                } else {
                                    Some(true)
                                };
                            }
                            cx.notify();
                        })),
                    )
                    .child("Subset:")
                    .child(
                        button(
                            "symbol-subset",
                            format!("{subset} ▾"),
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(WriterPopup::Symbol(d)) = &mut this.writer_popup {
                                d.menu = if d.menu == Some(false) {
                                    None
                                } else {
                                    Some(false)
                                };
                            }
                            cx.notify();
                        })),
                    ),
            );
            if let Some(font_menu) = dialog.menu {
                let items: Vec<String> = if font_menu {
                    std::iter::once("(normal text)".into())
                        .chain(wordcraft_fonts::FontDb::global().families())
                        .collect()
                } else {
                    SUBSETS
                        .iter()
                        .filter(|(_, a, b)| {
                            let i = dialog.form.chars.partition_point(|c| (*c as u32) < *a);
                            dialog.form.chars.get(i).is_some_and(|c| (*c as u32) <= *b)
                        })
                        .map(|(name, _, _)| (*name).into())
                        .collect()
                };
                let owner = cx.weak_entity();
                body = body.child(
                    uniform_list(
                        "symbol-choice-list",
                        items.len(),
                        move |range: std::ops::Range<usize>, _, _| {
                            range
                                .map(|index| {
                                    let label = items[index].clone();
                                    let owner = owner.clone();
                                    div()
                                        .id(("symbol-choice", index))
                                        .h(scaled(30.))
                                        .px(scaled(8.))
                                        .flex()
                                        .items_center()
                                        .cursor_pointer()
                                        .hover(|s| s.bg(p.hover))
                                        .child(label.clone())
                                        .on_click(move |_, _, cx| {
                                            let _ = owner.update(cx, |this, cx| {
                                                if let Some(WriterPopup::Symbol(d)) =
                                                    &mut this.writer_popup
                                                {
                                                    if font_menu {
                                                        d.form.font = if label == "(normal text)" {
                                                            String::new()
                                                        } else {
                                                            label.clone()
                                                        };
                                                    } else {
                                                        d.form.jump_to(&label);
                                                    }
                                                    d.refresh(cx);
                                                    d.menu = None;
                                                }
                                                cx.notify();
                                            });
                                        })
                                })
                                .collect()
                        },
                    )
                    .w_full()
                    .h(scaled(180.))
                    .border_1()
                    .border_color(p.line),
                );
            }
            let chars = dialog.form.chars.clone();
            let family = dialog.form.shown_font().to_string();
            let selected = dialog.form.selected;
            let owner = cx.weak_entity();
            body = body.child(
                div()
                    .id("symbol-grid-horizontal")
                    .w_full()
                    .overflow_x_scroll()
                    .child(
                        uniform_list(
                            "symbol-grid",
                            chars.len().div_ceil(GRID_COLS),
                            move |range: std::ops::Range<usize>, _, _| {
                                range
                                    .map(|row| {
                                        let mut line = div().flex().w_full().h(scaled(CELL));
                                        for ch in chars
                                            .iter()
                                            .skip(row * GRID_COLS)
                                            .take(GRID_COLS)
                                            .copied()
                                        {
                                            let owner = owner.clone();
                                            let active = selected == Some(ch);
                                            line = line.child(
                                                div()
                                                    .id(("symbol-glyph", ch as usize))
                                                    .w(scaled(CELL))
                                                    .h(scaled(CELL))
                                                    .flex_shrink_0()
                                                    .border_1()
                                                    .border_color(p.line)
                                                    .bg(if active { p.accent } else { p.surface })
                                                    .cursor_pointer()
                                                    .hover(|s| s.bg(p.hover))
                                                    .child(glyph(
                                                        family.clone(),
                                                        ch,
                                                        if active { p.accent_ink } else { p.ink },
                                                    ))
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        move |event, _, cx| {
                                                            cx.stop_propagation();
                                                            let double = event.click_count == 2;
                                                            let _ = owner.update(cx, |this, cx| {
                                                                if let Some(WriterPopup::Symbol(
                                                                    d,
                                                                )) = &mut this.writer_popup
                                                                {
                                                                    d.form.selected = Some(ch);
                                                                    d.refresh(cx);
                                                                }
                                                                if double {
                                                                    this.writer_insert_symbol(cx);
                                                                }
                                                                cx.notify();
                                                            });
                                                        },
                                                    ),
                                            );
                                        }
                                        line
                                    })
                                    .collect()
                            },
                        )
                        .track_scroll(dialog.scroll.clone())
                        .w(scaled(CELL * GRID_COLS as f32))
                        .h(scaled(CELL * GRID_ROWS as f32)),
                    ),
            );
            if dialog.form.chars.is_empty() {
                body = body.child(
                    div()
                        .text_color(p.muted)
                        .child("This font has no characters to show."),
                );
            }
            let mut recent_row = div().flex().h(scaled(CELL));
            for (index, recent) in self
                .writer_recent_symbols
                .iter()
                .take(GRID_COLS)
                .enumerate()
            {
                let Some(ch) = recent.ch.chars().next() else {
                    continue;
                };
                let family = recent.font.clone();
                let shown = if family.is_empty() {
                    dialog.form.text_font.clone()
                } else {
                    family.clone()
                };
                recent_row = recent_row.child(
                    div()
                        .id(("recent-symbol", index))
                        .w(scaled(CELL))
                        .h_full()
                        .border_1()
                        .border_color(p.line)
                        .cursor_pointer()
                        .child(glyph(shown, ch, p.ink))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                if let Some(WriterPopup::Symbol(d)) = &mut this.writer_popup {
                                    d.form.font = family.clone();
                                    d.form.selected = Some(ch);
                                    d.refresh(cx);
                                    d.form.scroll_to = d.form.row_of(ch);
                                    d.scroll_selection();
                                }
                                if event.click_count == 2 {
                                    this.writer_insert_symbol(cx);
                                }
                                cx.notify();
                            }),
                        ),
                );
            }
            body = body
                .child("Recently used symbols:")
                .child(
                    div()
                        .id("recent-symbol-horizontal")
                        .w_full()
                        .overflow_x_scroll()
                        .child(recent_row),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(scaled(8.))
                        .child(
                            dialog
                                .form
                                .selected
                                .map(|c| format!("U+{:04X}", c as u32))
                                .unwrap_or_default(),
                        )
                        .child(div().flex_1())
                        .child("Character code:")
                        .child(div().w(scaled(75.)).child(dialog.code.clone()))
                        .child("from Unicode (hex)")
                        .flex_wrap(),
                );
        }
        if !dialog.error.is_empty() {
            body = body.child(div().text_color(p.danger).child(dialog.error.clone()));
        }
        body.child(
            div()
                .flex()
                .justify_end()
                .gap(scaled(8.))
                .child(
                    button("symbol-insert", "Insert", p, ButtonVariant::Primary)
                        .on_click(cx.listener(|this, _, _, cx| this.writer_insert_symbol(cx))),
                )
                .child(
                    button("symbol-close", "Close", p, ButtonVariant::Secondary).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.writer_popup = None;
                            this.writer_form_subscriptions.clear();
                            window.focus(&this.writer_focus);
                            cx.notify();
                        }),
                    ),
                ),
        )
        .into_any_element()
    }
}

impl EditorView {
    pub(super) fn writer_symbol_gallery(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let mut items = self.writer_recent_symbols.clone();
        for ch in [
            "©", "®", "™", "§", "¶", "€", "£", "¥", "°", "±", "≠", "≤", "≥", "÷", "×", "∞", "µ",
            "α", "β", "π", "Ω", "∑", "√", "→", "←", "✓", "★", "♥", "—", "…",
        ] {
            if !items
                .iter()
                .any(|item| item.ch == ch && item.font.is_empty())
            {
                items.push(RecentSymbol {
                    ch: ch.into(),
                    font: String::new(),
                });
            }
        }
        items.truncate(30);
        let mut body = div().w_full().flex().flex_col().gap(scaled(4.));
        for (row, items) in items.chunks(6).enumerate() {
            let mut line = div().flex();
            for (col, item) in items.iter().enumerate() {
                let item = item.clone();
                let label = item.ch.clone();
                line = line.child(
                    button(
                        ("symbol-gallery", row * 6 + col),
                        label,
                        p,
                        ButtonVariant::Ghost,
                    )
                    .w(scaled(38.))
                    .h(scaled(34.))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let params = if item.font.is_empty() {
                            json!({"char":item.ch})
                        } else {
                            json!({"char":item.ch,"font":item.font})
                        };
                        if this.execute("insert.symbol", params, cx).is_ok() {
                            this.writer_recent_symbols.retain(|old| *old != item);
                            this.writer_recent_symbols.insert(0, item.clone());
                            this.writer_recent_symbols.truncate(RECENT_SYMBOLS);
                            this.writer_popup = None;
                            window.focus(&this.writer_focus);
                        }
                        cx.notify();
                    })),
                );
            }
            body = body.child(line);
        }
        body.child(
            button("more-symbols", "More Symbols…", p, ButtonVariant::Secondary).on_click(
                cx.listener(|this, _, window, cx| this.writer_open_symbol(0, window, cx)),
            ),
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{RecentSymbol, SymbolForm, subset_of};
    use wordcraft_engine::{Session, doc::Document};
    #[test]
    fn symbol_code_requires_font_coverage_and_keeps_selection_when_invalid() {
        let session = Session::new(Document::from_text(""));
        let mut form = SymbolForm::new(&session, None, 0);
        form.load();
        assert!(form.select_code("U+0041"));
        assert_eq!(form.selected, Some('A'));
        assert!(!form.select_code("D800"));
        assert!(!form.select_code("110000"));
        assert!(!form.select_code("not hex"));
        assert_eq!(form.selected, Some('A'));
        assert_eq!(subset_of('A'), Some("Basic Latin"));
        form.jump_to("Greek and Coptic");
        assert!(
            form.selected
                .is_some_and(|c| (0x0370..=0x03ff).contains(&(c as u32)))
        );
    }
    #[test]
    fn recent_symbol_keeps_font_and_inserts_with_engine_undo() {
        let mut session = Session::new(Document::from_text(""));
        let mut form = SymbolForm::new(
            &session,
            Some(RecentSymbol {
                ch: "Ω".into(),
                font: "DejaVu Sans".into(),
            }),
            0,
        );
        form.load();
        assert_eq!(form.selected, Some('Ω'));
        let params = form.params().unwrap();
        assert_eq!(params["font"], "DejaVu Sans");
        session.run("insert.symbol", &params).unwrap();
        assert_eq!(
            session
                .doc
                .plain_text(wordcraft_engine::doc::StoryRef::Body)
                .trim(),
            "Ω"
        );
        session.run("edit.undo", &serde_json::json!({})).unwrap();
        assert!(
            session
                .doc
                .plain_text(wordcraft_engine::doc::StoryRef::Body)
                .trim()
                .is_empty()
        );
    }
}
