//! Native counterparts of Writer's ribbon menus and command forms.
use super::{EditorRequested, EditorView, Engine};
use crate::{
    components::{ButtonVariant, button},
    editors::{
        input::{Submitted, TextInput},
        vector_icons::writer_icon,
    },
    theme::{Palette, scaled},
};
use gpui::{prelude::*, *};
use serde_json::{Value, json};

pub(super) struct WriterField {
    label: String,
    key: String,
    kind: &'static str,
    input: Entity<TextInput>,
}
pub(super) enum WriterPopup {
    Tabs(super::writer_tabs::TabsDialog),
    Paragraph(super::writer_paragraph::ParagraphDialog),
    Font(super::writer_font_dialog::FontDialog),
    Find(super::writer_find::FindDialog),
    PageSetup(super::writer_page_setup::PageSetupDialog),
    Columns(super::writer_columns::ColumnsDialog),
    TableProperties(super::writer_table_properties::TablePropertiesDialog),
    Borders(super::writer_borders::BordersDialog),
    Symbol(super::writer_symbol::SymbolDialog),
    SymbolGallery,
    Field(super::writer_field::FieldDialog),
    Styles(super::writer_styles::StylesDialog),
    Mailings(super::writer_mailings::MailingsDialog),
    Menu {
        title: String,
        items: Vec<(String, String, Value)>,
    },
    Form {
        title: String,
        command: String,
        fields: Vec<WriterField>,
    },
    Information {
        title: String,
        text: String,
    },
}

impl WriterPopup {
    pub(super) fn set_dark(&mut self, dark: bool, cx: &mut App) {
        match self {
            Self::Tabs(form) => form.set_dark(dark, cx),
            Self::Paragraph(form) => form.set_dark(dark, cx),
            Self::Font(form) => form.set_dark(dark, cx),
            Self::Find(form) => form.set_dark(dark, cx),
            Self::PageSetup(form) => form.set_dark(dark, cx),
            Self::Columns(form) => form.set_dark(dark, cx),
            Self::TableProperties(form) => form.set_dark(dark, cx),
            Self::Borders(form) => form.set_dark(dark, cx),
            Self::Symbol(form) => form.set_dark(dark, cx),
            Self::SymbolGallery => {}
            Self::Field(form) => form.set_dark(dark, cx),
            Self::Styles(form) => form.set_dark(dark, cx),
            Self::Mailings(form) => form.set_dark(dark, cx),
            Self::Form { fields, .. } => {
                for field in fields {
                    field.input.update(cx, |input, cx| input.set_dark(dark, cx));
                }
            }
            Self::Menu { .. } | Self::Information { .. } => {}
        }
    }
}

impl EditorView {
    fn writer_insert_picture(&mut self, cx: &mut Context<Self>) {
        let selection_token = self.focus_revision;
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Insert picture".into()),
        });
        cx.spawn(async move |this, cx| {
            let path = match picker.await {
                Ok(Ok(Some(paths))) => match paths.into_iter().next() {
                    Some(path) => path,
                    None => return,
                },
                _ => return,
            };
            let task = cx.background_executor().spawn(async move {
                use base64::Engine as _;
                let bytes = crate::editors::read_document(&path)?;
                if bytes.len() > 200 * 1024 * 1024 {
                    return Err("Image exceeds 200 MB".to_owned());
                }
                let (w, h) = wordcraft_engine::render::image_size(&bytes)
                    .ok_or("Choose a supported PNG, JPEG, GIF, WebP, or BMP image")?;
                if u64::from(w) * u64::from(h) > 32_000_000 {
                    return Err("Image exceeds the 32 megapixel editing limit".to_owned());
                }
                Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
            });
            let result = task.await;
            let _ = this.update(cx, |v, cx| {
                match result {
                    Ok(data) if v.focus_revision == selection_token => {
                        v.command("insert.picture", json!({"data":data}), cx)
                    }
                    Ok(_) => v.status =
                        "Insertion point changed. Choose Insert Picture again at the new location."
                            .into(),
                    Err(error) => v.status = error,
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub(super) fn writer_command_search(&mut self, query: &str, cx: &mut Context<Self>) {
        self.focus_revision = self.focus_revision.wrapping_add(1);
        if query.trim().is_empty() {
            self.writer_popup = None;
            cx.notify();
            return;
        }
        let Engine::Writer(e) = &self.engine else {
            return;
        };
        let query = query.to_lowercase();
        let entries = e
            .session
            .registry
            .all()
            .iter()
            .filter(|spec| {
                spec.location != "Agents"
                    && (spec.label.to_lowercase().contains(&query)
                        || spec.location.to_lowercase().contains(&query))
            })
            .take(40)
            .map(|spec| {
                (
                    format!("{} · {}", spec.label, spec.location),
                    spec.id.to_owned(),
                    json!({"_ui_form":true}),
                )
            })
            .collect();
        self.writer_menu("Commands", entries, cx);
    }
    pub(super) fn writer_side_panels(
        &self,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let Engine::Writer(e) = &self.engine else {
            return None;
        };
        let (navigation, comments, styles) = (
            e.session.view.nav_pane,
            e.session.view.comments_pane,
            e.session.view.styles_pane,
        );
        if !navigation && !comments && !styles && !e.session.view.style_inspector {
            return None;
        }
        let mut panel = div()
            .id("writer-side-panels")
            .w(scaled(190.0))
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .bg(p.surface)
            .border_l_1()
            .border_color(p.line)
            .p(scaled(10.0))
            .flex()
            .flex_col()
            .gap(scaled(10.0));
        if navigation {
            panel = panel.child(div().font_weight(FontWeight::SEMIBOLD).child("Navigation"));
            let mut count = 0;
            for (index, block) in e.session.doc.body.iter().enumerate() {
                let Some(para) = block.as_para() else {
                    continue;
                };
                if !para
                    .props
                    .style
                    .as_deref()
                    .is_some_and(|s| s.starts_with("Heading") || s == "Title")
                {
                    continue;
                }
                count += 1;
                let text = para.text.to_string();
                panel = panel.child(
                    button(("writer-heading", index), text, p, ButtonVariant::Ghost).on_click(
                        cx.listener(move |v, _, w, cx| {
                            if let Engine::Writer(e) = &mut v.engine {
                                let pos = wordcraft_engine::doc::Pos::body(index, 0);
                                let _ = e.select(pos.clone(), pos.clone());
                                if let Some(caret) =
                                    v.writer_layout.as_ref().and_then(|l| l.caret(&pos))
                                {
                                    v.page = caret.page;
                                }
                            }
                            v.render_document(cx);
                            w.focus(&v.writer_focus);
                            cx.notify();
                        }),
                    ),
                );
                if count >= 1000 {
                    break;
                }
            }
            if count == 0 {
                panel = panel.child(
                    div()
                        .text_color(p.muted)
                        .child("Apply a heading style to navigate your document here."),
                );
            }
        }
        if comments {
            panel = panel.child(div().font_weight(FontWeight::SEMIBOLD).child("Comments"));
            if e.session.doc.comments.is_empty() {
                panel = panel.child(
                    div()
                        .text_color(p.muted)
                        .child("Select text and choose New Comment."),
                );
            }
            for (id, comment) in e.session.doc.comments.iter().take(1000) {
                let id = *id;
                panel = panel.child(
                    div()
                        .pb(scaled(10.0))
                        .border_b_1()
                        .border_color(p.line)
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(comment.author.clone()),
                        )
                        .child(
                            e.session
                                .doc
                                .plain_text(wordcraft_engine::doc::StoryRef::Part(comment.part)),
                        )
                        .child(
                            div()
                                .flex()
                                .gap(scaled(4.0))
                                .child(
                                    button(
                                        ("writer-comment-resolve", id as usize),
                                        if comment.resolved {
                                            "Reopen"
                                        } else {
                                            "Resolve"
                                        },
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .on_click(cx.listener(
                                        move |v, _, w, cx| {
                                            v.ribbon_action(
                                                "review.resolveComment",
                                                json!({"id":id}),
                                                w,
                                                cx,
                                            )
                                        },
                                    )),
                                )
                                .child(
                                    button(
                                        ("writer-comment-delete", id as usize),
                                        "Delete",
                                        p,
                                        ButtonVariant::Ghost,
                                    )
                                    .on_click(cx.listener(
                                        move |v, _, w, cx| {
                                            v.ribbon_action(
                                                "review.deleteComment",
                                                json!({"id":id}),
                                                w,
                                                cx,
                                            )
                                        },
                                    )),
                                ),
                        ),
                );
            }
        }
        let mut panes = div().h_full().flex().min_h_0().flex_shrink_0();
        if navigation || comments {
            panes = panes.child(panel);
        }
        if styles {
            panes = panes.child(
                div()
                    .id("writer-styles-pane")
                    .w(scaled(180.))
                    .h_full()
                    .min_h_0()
                    .flex_shrink_0()
                    .overflow_y_scroll()
                    .bg(p.surface)
                    .border_l_1()
                    .border_color(p.line)
                    .p(scaled(10.))
                    .child(self.writer_styles_panel(p, cx)),
            );
        }
        if e.session.view.style_inspector {
            panes = panes.child(
                div()
                    .id("writer-style-inspector")
                    .w(scaled(180.))
                    .h_full()
                    .min_h_0()
                    .flex_shrink_0()
                    .overflow_y_scroll()
                    .bg(p.surface)
                    .border_l_1()
                    .border_color(p.line)
                    .p(scaled(10.))
                    .child(self.writer_style_inspector(p, cx)),
            );
        }
        Some(panes.into_any_element())
    }
    fn writer_menu(
        &mut self,
        title: &str,
        items: Vec<(String, String, Value)>,
        cx: &mut Context<Self>,
    ) {
        self.writer_form_subscriptions.clear();
        self.writer_popup = Some(WriterPopup::Menu {
            title: title.into(),
            items,
        });
        cx.notify();
    }
    fn writer_form(
        &mut self,
        id: &str,
        title: &str,
        fields: &[(&str, &str, &str, &'static str)],
        cx: &mut Context<Self>,
    ) {
        self.writer_form_subscriptions.clear();
        let fields = fields
            .iter()
            .map(|(label, key, value, kind)| {
                let input = cx.new(|cx| TextInput::new(value, self.dark, cx));
                self.writer_form_subscriptions.push(
                    cx.subscribe(&input, |this, _, _: &Submitted, cx| {
                        this.submit_writer_form(cx)
                    }),
                );
                WriterField {
                    label: (*label).into(),
                    key: (*key).into(),
                    kind,
                    input,
                }
            })
            .collect();
        self.writer_popup = Some(WriterPopup::Form {
            title: title.into(),
            command: id.into(),
            fields,
        });
        cx.notify();
    }
    fn submit_writer_form(&mut self, cx: &mut Context<Self>) {
        let Some(WriterPopup::Form {
            command, fields, ..
        }) = &self.writer_popup
        else {
            return;
        };
        let command = command.clone();
        let mut params = serde_json::Map::new();
        for field in fields {
            let text = field.input.read(cx).text().trim();
            let value = match field.kind {
                "number" => match text.parse::<f64>().ok().filter(|n| n.is_finite()) {
                    Some(value) => json!(value),
                    None => {
                        self.status = format!("Enter a number for {}", field.label);
                        cx.notify();
                        return;
                    }
                },
                "integer" => match text.parse::<u64>() {
                    Ok(value) => json!(value),
                    Err(_) => {
                        self.status = format!("Enter a whole number for {}", field.label);
                        cx.notify();
                        return;
                    }
                },
                _ => json!(text),
            };
            params.insert(field.key.clone(), value);
        }
        match self.execute(&command, Value::Object(params), cx) {
            Ok(_) => {
                self.writer_popup = None;
                self.writer_popup_refocus = true;
                self.writer_form_subscriptions.clear();
                self.status.clear();
            }
            Err(error) => self.status = error,
        }
        cx.notify();
    }
    fn writer_information(&mut self, title: &str, text: String, cx: &mut Context<Self>) {
        self.writer_popup = Some(WriterPopup::Information {
            title: title.into(),
            text,
        });
        cx.notify();
    }
    pub(super) fn writer_control(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let choice = |label: &str, command: &str, params: Value| {
            (label.to_owned(), command.to_owned(), params)
        };
        match id {
            "styles.manage" => self.writer_open_styles(String::new(),false,cx),
            "styles.create" | "ui.newStyle" => {
                let base=match &self.engine {Engine::Writer(e)=>wordcraft_engine::cmd::format::state(&e.session)["style"].as_str().unwrap_or("Normal").to_owned(),_=>"Normal".into()};
                self.writer_open_new_style(base,false,window,cx);
            },
            "styles.modify" | "ui.modifyStyle" => {
                let id=match &self.engine {Engine::Writer(e)=>wordcraft_engine::cmd::format::state(&e.session)["style"].as_str().unwrap_or("Normal").to_owned(),_=>"Normal".into()};
                self.writer_open_modify_style(&id,false,window,cx);
            },
            "para.tabs" => self.writer_open_tabs(cx),
            "layout.pageSetup" => self.writer_open_page_setup(window,cx),
            "ui.columns" => self.writer_open_columns(window,cx),
            "format.fontDialog" => self.writer_open_font(window, cx),
            "design.pageBorders" => self.writer_open_borders(1,cx),
            "ui.borders" => self.writer_open_borders(0,cx),
            "ui.shading" => self.writer_open_borders(2,cx),
            "para.dialog" | "para.asianTypography" => self.writer_open_paragraph(id == "para.asianTypography", window, cx),
            "insert.picture"=>self.writer_insert_picture(cx),
            "edit.goto"=>self.writer_form(id,"Go To",&[("Page","page","1","integer")],cx),
            "ui.findMenu" => self.writer_menu("Find", vec![
                choice("Find", "edit.find", json!({"_ui_form":true})),
                choice("Advanced Find…", "edit.advancedFind", json!({"_ui_form":true})),
                choice("Go To…", "edit.goto", json!({"_ui_form":true})),
            ], cx),
            "ui.selectMenu" => self.writer_menu("Select", vec![
                choice("Select All", "select.all", json!({})),
                choice("Select Paragraph", "select.paragraph", json!({})),
                choice("Select Sentence", "select.sentence", json!({})),
            ], cx),
            "edit.find"|"edit.advancedFind"=>self.writer_open_find(false,window,cx),
            "edit.replace"|"edit.replaceAll"=>self.writer_open_find(true,window,cx),
            "help.commands"=>self.writer_command_search("Home",cx),
            "file.new" => cx.emit(EditorRequested::New(self.kind)),
            "file.open" => cx.emit(EditorRequested::Open),
            "design.theme"|"design.themeColors" => self.writer_menu("Themes", wordcraft_engine::cmd::design::THEMES.iter().map(|(name,..)|choice(name,id,json!({"name":name}))).collect(),cx),
            "design.themeFonts" => self.writer_menu("Theme Fonts",wordcraft_engine::cmd::design::THEMES.iter().map(|(name,heading,body,_)|choice(&format!("{name}: {heading} / {body}"),id,json!({"heading":heading,"body":body}))).collect(),cx),
            "design.paragraphSpacing" => self.writer_menu("Paragraph Spacing",[("Default","default"),("No Paragraph Space","none"),("Compact","compact"),("Tight","tight"),("Open","open"),("Relaxed","relaxed"),("Double","double")].into_iter().map(|(name,value)|choice(name,id,json!({"value":value}))).collect(),cx),
            "design.watermark" => self.writer_form(id,"Watermark",&[("Text","text","DRAFT","text")],cx),
            "format.highlight"=>self.writer_menu("Text Highlight Color",[("Yellow","yellow"),("Bright Green","brightGreen"),("Turquoise","turquoise"),("Pink","pink"),("Blue","blue"),("Red","red"),("Dark Blue","darkBlue"),("Teal","teal"),("Green","green"),("Violet","violet"),("No Color","none")].into_iter().map(|(label,color)|choice(label,id,json!({"color":color}))).collect(),cx),
            "design.pageColor"|"format.color"|"para.shading"|"table.shading"|"shape.fill"=>self.writer_menu("Color",[("Black","000000"),("White","FFFFFF"),("Dark Gray","444444"),("Light Gray","DDDDDD"),("Blue","2F5496"),("Teal","2B6F7A"),("Green","548235"),("Yellow","FFD966"),("Orange","ED7D31"),("Red","C00000"),("Purple","7030A0")].into_iter().map(|(label,color)|choice(label,id,json!({"color":color}))).collect(),cx),
            "format.changeCase"=>self.writer_menu("Change Case",[("Sentence case.","sentence"),("lowercase","lower"),("UPPERCASE","upper"),("Capitalize Each Word","title"),("tOGGLE cASE","toggle")].into_iter().map(|(label,mode)|choice(label,id,json!({"mode":mode}))).collect(),cx),
            "format.effectsMenu"=>self.writer_menu("Text Effects and Typography",[("Outline","format.outline"),("Shadow","format.shadow"),("Small Caps","format.smallCaps"),("All Caps","format.allCaps"),("Double Strikethrough","format.doubleStrikethrough")].into_iter().map(|(label,command)|choice(label,command,json!({}))).collect(),cx),
            "para.lineSpacing"=>self.writer_menu("Line and Paragraph Spacing",[1.0,1.15,1.5,2.0,2.5,3.0].into_iter().map(|multiple|choice(&format!("{multiple}"),id,json!({"value":multiple}))).collect(),cx),
            "para.borders"=>{let mut items:Vec<_>=[("No Border","none"),("Bottom Border","bottom"),("Top Border","top"),("Left Border","left"),("Right Border","right"),("All Borders","all"),("Outside Borders","outside")].into_iter().map(|(label,kind)|choice(label,id,json!({"kind":kind}))).collect();items.push(choice("Borders and Shading…","ui.borders",json!({"_ui_form":true})));self.writer_menu("Borders",items,cx);},
            "references.toc" => self.writer_menu("Table of Contents",vec![choice("Automatic Table 1 (3 levels)",id,json!({"levels":3})),choice("Automatic Table 2 (2 levels)",id,json!({"levels":2,"title":"Table of Contents"})),choice("Remove Table of Contents","references.removeToc",json!({}))],cx),
            "references.addText" => self.writer_menu("Add Text",(0..=3).map(|level|choice(if level==0 {"Do Not Show in TOC"} else { ["","Level 1","Level 2","Level 3"][level] },id,json!({"level":level}))).collect(),cx),
            "references.citationStyle"=>self.writer_menu("Citation Style",wordcraft_engine::cmd::citations::STYLES.iter().map(|style|choice(style.name,id,json!({"style":style.name}))).collect(),cx),
            "mailings.start"=>self.writer_menu("Start Mail Merge",[("Letters","letters"),("E-mail Messages","emails"),("Envelopes","envelopes"),("Labels","labels"),("Directory","directory"),("Normal Word Document","normal")].into_iter().map(|(label,kind)|choice(label,id,json!({"kind":kind}))).collect(),cx),
            "mailings.finish" => self.writer_replace_command("mailings.finish",window,cx),
            "mailings.envelopes" => self.writer_replace_command("mailings.envelopes",window,cx),
            "mailings.labels" => self.writer_replace_command("mailings.labels",window,cx),
            "mailings.recipients" => self.writer_menu("Select Recipients",vec![
                choice("Type a New List…","ui.recipient.new",json!({"_ui_form":true})),
                choice("Use an Existing List…","ui.openRecipientList",json!({"_ui_form":true})),
            ],cx),
            "ui.recipient.new" => self.writer_open_mailings(super::writer_mailings::MailingsKind::Recipients{fresh:true},window,cx),
            "mailings.editRecipients" => self.writer_open_mailings(super::writer_mailings::MailingsKind::Recipients{fresh:false},window,cx),
            "ui.openRecipientList" => self.writer_pick_recipients(cx),
            "mailings.insertField" => self.writer_open_mailings(super::writer_mailings::MailingsKind::Insert,window,cx),
            "mailings.findRecipient" => self.writer_open_mailings(super::writer_mailings::MailingsKind::Find,window,cx),
            "mailings.matchFields" => self.writer_open_mailings(super::writer_mailings::MailingsKind::Match,window,cx),
            "mailings.checkErrors" => self.writer_open_mailings(super::writer_mailings::MailingsKind::Errors,window,cx),
            "ui.mergeIf" => self.writer_open_mailings(super::writer_mailings::MailingsKind::Rule{skip:false,menu:false},window,cx),
            "ui.mergeSkipIf" => self.writer_open_mailings(super::writer_mailings::MailingsKind::Rule{skip:true,menu:false},window,cx),
            "mailings.rules" => self.writer_menu("Rules",vec![
                choice("If…Then…Else…","ui.mergeIf",json!({"_ui_form":true})),
                choice("Merge Record #","mailings.rules",json!({"rule":"MERGEREC"})),
                choice("Next Record","mailings.rules",json!({"rule":"NEXT"})),
                choice("Skip Record If…","ui.mergeSkipIf",json!({"_ui_form":true})),
            ],cx),
            "help.about"=>self.writer_information("Writer", "Polymath Writer uses the local WordCraft document engine. Documents remain on this Mac. Use the ribbon to write, format, review, and save a copy.".into(),cx),
            "table.properties" => self.writer_open_table_properties(window,cx),
            "table.select" => self.writer_menu("Select", [("Select Cell","table.selectCell"),("Select Row","table.selectRow"),("Select Table","table.selectTable")].into_iter().map(|(label,command)|choice(label,command,json!({}))).collect(),cx),
            "table.delete" => self.writer_menu("Delete", [("Delete Cells","table.deleteCells"),("Delete Columns","table.deleteColumn"),("Delete Rows","table.deleteRow"),("Delete Table","table.deleteTable")].into_iter().map(|(label,command)|choice(label,command,json!({}))).collect(),cx),
            "table.autofit" => self.writer_menu("AutoFit", [("AutoFit Contents","contents"),("AutoFit Window","window"),("Fixed Column Width","fixed")].into_iter().map(|(label,mode)|choice(label,id,json!({"mode":mode}))).collect(),cx),
            "table.cellAlign" => self.writer_menu("Cell Alignment", [("Top Left","topLeft"),("Top Center","topCenter"),("Top Right","topRight"),("Center Left","centerLeft"),("Center","center"),("Center Right","centerRight"),("Bottom Left","bottomLeft"),("Bottom Center","bottomCenter"),("Bottom Right","bottomRight")].into_iter().map(|(label,value)|choice(label,id,json!({"value":value}))).collect(),cx),
            "table.split" => self.writer_form(id,"Split Cells",&[("Columns","columns","2","number")],cx),
            "table.rowHeight" => self.writer_form(id,"Row Height",&[("Height (points)","height","24","number")],cx),
            "table.columnWidth" => self.writer_form(id,"Column Width",&[("Width (points)","width","96","number")],cx),
            "table.formula" => self.writer_form(id,"Formula",&[("Formula","formula","=SUM(ABOVE)","text")],cx),
            "table.borders" => self.writer_menu("Table Borders", [("All Borders","all"),("Outside Borders","outside"),("Inside Borders","inside"),("No Border","none"),("Top Border","top"),("Bottom Border","bottom")].into_iter().map(|(label,kind)|choice(label,id,json!({"kind":kind}))).collect(),cx),
            "table.style" => {
                let items = if let Engine::Writer(e) = &self.engine { e.session.doc.styles.styles.iter().filter(|style|style.kind == wordcraft_engine::doc::StyleKind::Table && !style.hidden).map(|style|choice(&style.name,id,json!({"style":style.id}))).collect() } else { Vec::new() };
                self.writer_menu("Table Styles",items,cx);
            },
            "table.look" => {
                let items = if let Engine::Writer(e) = &self.engine {
                    e.session.sel.focus.path.cell().and_then(|(path,_,_)|e.session.doc.table(e.session.sel.focus.story,&path)).map(|table| {
                        let l=table.props.look;
                        [("Header Row","headerRow",l.header_row),("Total Row","totalRow",l.total_row),("Banded Rows","bandedRows",l.banded_rows),("First Column","firstColumn",l.first_column),("Last Column","lastColumn",l.last_column),("Banded Columns","bandedColumns",l.banded_columns)].into_iter().map(|(label,key,on)|choice(&format!("{} {label}",if on {"✓"} else {""}),id,json!({key:!on}))).collect()
                    }).unwrap_or_default()
                } else {Vec::new()};
                self.writer_menu("Table Style Options",items,cx);
            },
            "picture.corrections" => self.writer_menu("Corrections", [("Brighter +20%",20.0,0.0),("Darker −20%",-20.0,0.0),("More Contrast +20%",0.0,20.0),("Less Contrast −20%",0.0,-20.0)].into_iter().map(|(label,brightness,contrast)|choice(label,id,json!({"brightness":brightness,"contrast":contrast}))).collect(),cx),
            "picture.color" => self.writer_menu("Picture Color", [("Grayscale","grayscale"),("Sepia","sepia"),("Washout","washout")].into_iter().map(|(label,mode)|choice(label,id,json!({"mode":mode}))).collect(),cx),
            "picture.transparency" => self.writer_menu("Transparency", [0,15,30,50,65,80,95].into_iter().map(|percent|choice(&format!("{percent}%"),id,json!({"percent":percent}))).collect(),cx),
            "picture.style" => self.writer_menu("Picture Styles", [("Simple Frame","simpleFrame"),("Thick Frame","thickFrame"),("Rounded","rounded"),("Soft Edge","softEdge"),("Shadow","shadow")].into_iter().map(|(label,style)|choice(label,id,json!({"style":style}))).collect(),cx),
            "picture.border" => self.writer_menu("Picture Border", [("Thin",2),("Medium",4),("Thick",8)].into_iter().map(|(label,width)|choice(label,id,json!({"width":width}))).collect(),cx),
            "picture.size" => self.writer_form(id,"Object Size",&[("Width (points)","width","144","number"),("Height (points)","height","96","number")],cx),
            "picture.crop" => self.writer_form(id,"Crop",&[("Left (0–0.45)","left","0","number"),("Top (0–0.45)","top","0","number"),("Right (0–0.45)","right","0","number"),("Bottom (0–0.45)","bottom","0","number")],cx),
            "picture.altText" => self.writer_form(id,"Alt Text",&[("Description","text","","text")],cx),
            "file.save" => self.save(cx),
            "file.saveAs" => self.save_as(cx),
            "file.exportPdf" => self.save_to(None, Some("Document.pdf"), cx),
            "insert.table" => {
                self.writer_form("insert.table", "Insert Table", &[
                    ("Number of columns", "cols", "5", "integer"),
                    ("Number of rows", "rows", "2", "integer"),
                ], cx);
                if let Some(WriterPopup::Form {fields,..}) = &self.writer_popup {
                    if let Some(field) = fields.first() {window.focus(&field.input.focus_handle(cx));}
                }
            },
            "insert.link" => self.writer_form(
                "insert.link",
                "Insert Link",
                &[
                    ("Address", "url", "https://", "text"),
                    ("Text to display", "text", "", "text"),
                ],
                cx,
            ),
            "insert.bookmark" => self.writer_form(
                "insert.bookmark",
                "Bookmark",
                &[("Name", "name", "", "text")],
                cx,
            ),
            "insert.symbol" => {self.writer_popup=Some(WriterPopup::SymbolGallery);},
            "ui.field" | "insert.field" => self.writer_open_field(window,cx),
            "insert.quickParts" => {
                let mut items=if let Engine::Writer(editor)=&self.engine {
                    editor.session.building_blocks.keys().map(|name|choice(name,"insert.quickParts",json!({"insert":name}))).collect::<Vec<_>>()
                } else {Vec::new()};
                items.push(choice("Field…","ui.field",json!({"_ui_form":true})));
                self.writer_menu("Quick Parts",items,cx);
            }
            "ui.symbol" => self.writer_open_symbol(0,window,cx),
            "ui.specialCharacters" => self.writer_open_symbol(1,window,cx),
            "review.newComment" => self.writer_form(
                "review.newComment",
                "New Comment",
                &[("Comment", "text", "", "text")],
                cx,
            ),
            "insert.shape" => self.writer_menu(
                "Shapes",
                [
                    ("Rectangle", "rectangle"),
                    ("Rounded Rectangle", "roundedRectangle"),
                    ("Oval", "ellipse"),
                    ("Triangle", "triangle"),
                    ("Diamond", "diamond"),
                    ("Line", "line"),
                    ("Arrow", "arrow"),
                    ("Star", "star"),
                    ("Heart", "heart"),
                ]
                .into_iter()
                .map(|(n, k)| choice(n, id, json!({"kind":k})))
                .collect(),
                cx,
            ),
            "layout.margins" => self.writer_menu(
                "Margins",
                [
                    ("Normal · 1 inch", "normal"),
                    ("Narrow · ½ inch", "narrow"),
                    ("Moderate", "moderate"),
                    ("Wide", "wide"),
                    ("Mirrored", "mirrored"),
                    ("Office 2003 Default", "office2003"),
                ]
                .into_iter()
                .map(|(n, k)| choice(n, id, json!({"preset":k})))
                .chain(std::iter::once(choice("Custom Margins…", "layout.pageSetup", json!({"_ui_form":true}))))
                .collect(),
                cx,
            ),
            "layout.orientation" => self.writer_menu(
                "Orientation",
                vec![
                    choice("Portrait", id, json!({"value":"portrait"})),
                    choice("Landscape", id, json!({"value":"landscape"})),
                ],
                cx,
            ),
            "layout.size" => self.writer_menu(
                "Paper Size",
                [
                    ("Letter",612.0,792.0),("Legal",612.0,1008.0),("Executive",522.0,756.0),
                    ("A3",841.89,1190.55),("A4",595.28,841.89),("A5",419.53,595.28),
                    ("B4 (JIS)",728.5,1031.8),("B5 (JIS)",515.9,728.5),("Tabloid",792.0,1224.0),
                    ("Statement",396.0,612.0),("Envelope #10",297.0,684.0),("Envelope DL",311.8,623.6),
                ]
                    .into_iter()
                    .map(|(name,width,height)| choice(&format!("{name}   {:.2}\" × {:.2}\"",width/72.,height/72.), id, json!({"name":name})))
                    .collect(),
                cx,
            ),
            "layout.columns" => self.writer_menu(
                "Columns",
                vec![
                    choice("One", id, json!({"count":1})),
                    choice("Two", id, json!({"count":2})),
                    choice("Three", id, json!({"count":3})),
                    choice("Left", id, json!({"preset":"left"})),
                    choice("Right", id, json!({"preset":"right"})),
                    choice("More Columns…", "ui.columns", json!({"_ui_form":true})),
                ],
                cx,
            ),
            "layout.break" => self.writer_menu(
                "Breaks",
                [
                    ("Page", "page"),
                    ("Column", "column"),
                    ("Text Wrapping", "textWrapping"),
                    ("Next Page", "nextPage"),
                    ("Continuous", "continuous"),
                    ("Even Page", "evenPage"),
                    ("Odd Page", "oddPage"),
                ]
                .into_iter()
                .map(|(n, k)| choice(n, id, json!({"kind":k})))
                .collect(),
                cx,
            ),
            "layout.lineNumbers" => self.writer_menu(
                "Line Numbers",
                [
                    ("None", "none"),
                    ("Continuous", "continuous"),
                    ("Restart Each Page", "restartPage"),
                    ("Restart Each Section", "restartSection"),
                ]
                .into_iter()
                .map(|(n, k)| choice(n, id, json!({"value":k})))
                .collect(),
                cx,
            ),
            "layout.hyphenation" => self.writer_menu(
                "Hyphenation",
                vec![
                    choice("Automatic", id, json!({"value":true})),
                    choice("None", id, json!({"value":false})),
                ],
                cx,
            ),
            "para.indents" => self.writer_form(
                id,
                "Paragraph Indents",
                &[
                    ("Left (points)", "left", "0", "number"),
                    ("Right (points)", "right", "0", "number"),
                ],
                cx,
            ),
            "para.spacing" => self.writer_form(
                id,
                "Paragraph Spacing",
                &[
                    ("Before (points)", "before", "0", "number"),
                    ("After (points)", "after", "0", "number"),
                ],
                cx,
            ),
            "insert.header" | "insert.footer" => self.writer_menu(
                if id == "insert.header" {
                    "Header"
                } else {
                    "Footer"
                },
                vec![
                    choice("Blank", id, json!({"preset":"blank"})),
                    choice("Blank (Three Columns)", id, json!({"preset":"blankThree"})),
                    if id == "insert.header" {
                        choice("Document Title", id, json!({"preset":"title"}))
                    } else {
                        choice("Page Number", id, json!({"preset":"pageNumber"}))
                    },
                ],
                cx,
            ),
            "insert.pageNumber" => self.writer_menu(
                "Page Number",
                vec![
                    choice("Top of Page", id, json!({"position":"top","align":"right"})),
                    choice(
                        "Bottom of Page",
                        id,
                        json!({"position":"bottom","align":"center"}),
                    ),
                    choice(
                        "Page X of Y",
                        id,
                        json!({"position":"bottom","format":"x of y"}),
                    ),
                    choice("Current Position", id, json!({"position":"current"})),
                ],
                cx,
            ),
            "review.markup" => self.writer_menu(
                "Display for Review",
                vec![
                    choice("All Markup", id, json!({"value":"all"})),
                    choice("No Markup", id, json!({"value":"noMarkup"})),
                ],
                cx,
            ),
            "review.accept" => self.writer_menu(
                "Accept",
                vec![
                    choice("Accept This Change", id, json!({})),
                    choice("Accept All Changes", "review.acceptAll", json!({})),
                ],
                cx,
            ),
            "review.reject" => self.writer_menu(
                "Reject",
                vec![
                    choice("Reject This Change", id, json!({})),
                    choice("Reject All Changes", "review.rejectAll", json!({})),
                ],
                cx,
            ),
            "arrange.rotate" => self.writer_menu(
                "Rotate",
                [
                    ("Rotate Right 90°", "right"),
                    ("Rotate Left 90°", "left"),
                    ("Flip Vertical", "flipVertical"),
                    ("Flip Horizontal", "flipHorizontal"),
                ]
                .into_iter()
                .map(|(n, k)| choice(n, id, json!({"direction":k})))
                .collect(),
                cx,
            ),
            "view.zoom" => {
                self.writer_form(id, "Zoom", &[("Percent", "value", "100", "number")], cx)
            }
            "review.wordCount" => {
                if let Engine::Writer(e) = &self.engine {
                    self.writer_information(
                        "Word Count",
                        format!(
                            "{} words\n{} characters\n{} paragraphs\n{} pages",
                            e.session.word_count(),
                            e.text().chars().count(),
                            e.session.doc.paragraph_count(),
                            self.pages
                        ),
                        cx,
                    )
                }
            }
            _ => {
                self.command(id, json!({}), cx);
                if let Engine::Writer(e) = &mut self.engine {
                    let requests = std::mem::take(&mut e.session.ui_requests);
                    if !requests.is_empty() {
                        self.status = "This command's native dialog is still being migrated".into();
                    }
                }
                window.focus(&self.writer_focus);
            }
        }
        cx.notify();
    }
    pub(super) fn writer_popup_view(
        &mut self,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let popup = self.writer_popup.as_ref()?;
        let title = match popup {
            WriterPopup::Tabs(_) => "Tabs".into(),
            WriterPopup::Paragraph(_) => "Paragraph".into(),
            WriterPopup::Font(_) => "Font".into(),
            WriterPopup::Find(_) => "Find and Replace".into(),
            WriterPopup::PageSetup(_) => "Page Setup".into(),
            WriterPopup::Columns(_) => "Columns".into(),
            WriterPopup::TableProperties(_) => "Table Properties".into(),
            WriterPopup::Borders(_) => "Borders and Shading".into(),
            WriterPopup::Symbol(_) | WriterPopup::SymbolGallery => "Symbol".into(),
            WriterPopup::Field(_) => "Field".into(),
            WriterPopup::Mailings(form) => form.title().into(),
            WriterPopup::Styles(form) => match form {
                super::writer_styles::StylesDialog::Manage { .. } => "Manage Styles",
                super::writer_styles::StylesDialog::Create { .. } => "Create New Style",
                super::writer_styles::StylesDialog::Modify { .. } => "Modify Style",
            }
            .into(),
            WriterPopup::Menu { title, .. }
            | WriterPopup::Form { title, .. }
            | WriterPopup::Information { title, .. } => title.clone(),
        };
        let mut body = div().flex().flex_col().gap(scaled(9.0));
        match popup {
            WriterPopup::Tabs(_) => body = body.child(self.writer_tabs_body(p, cx)),
            WriterPopup::Paragraph(_) => body = body.child(self.writer_paragraph_body(p, cx)),
            WriterPopup::Font(_) => body = body.child(self.writer_font_body(p, cx)),
            WriterPopup::Find(_) => body = body.child(self.writer_find_body(p, cx)),
            WriterPopup::PageSetup(_) => body = body.child(self.writer_page_setup_body(p, cx)),
            WriterPopup::Columns(_) => body = body.child(self.writer_columns_body(p, cx)),
            WriterPopup::TableProperties(_) => {
                body = body.child(self.writer_table_properties_body(p, cx))
            }
            WriterPopup::Borders(_) => body = body.child(self.writer_borders_body(p, cx)),
            WriterPopup::Symbol(_) => body = body.child(self.writer_symbol_body(p, cx)),
            WriterPopup::SymbolGallery => body = body.child(self.writer_symbol_gallery(p, cx)),
            WriterPopup::Field(_) => body = body.child(self.writer_field_body(p, cx)),
            WriterPopup::Styles(_) => body = body.child(self.writer_styles_body(p, cx)),
            WriterPopup::Mailings(_) => body = body.child(self.writer_mailings_body(p, cx)),
            WriterPopup::Menu { items, .. } => {
                for (index, (label, id, params)) in items.iter().enumerate() {
                    let id = id.clone();
                    let params = params.clone();
                    body = body.child(
                        button(
                            ("writer-menu-choice", index),
                            label.clone(),
                            p,
                            ButtonVariant::Secondary,
                        )
                        .on_click(cx.listener(move |v, _, w, cx| {
                            v.writer_popup = None;
                            if params.get("_ui_form").is_some() {
                                v.writer_control(&id, w, cx);
                            } else {
                                v.ribbon_action(&id, params.clone(), w, cx);
                            }
                        })),
                    );
                }
            }
            WriterPopup::Form {
                fields, command, ..
            } => {
                let table = command == "insert.table";
                for field in fields {
                    body = body.child(
                        div()
                            .w_full()
                            .flex()
                            .when(!table, |row| row.flex_col())
                            .when(table, |row| row.items_center())
                            .gap(scaled(8.0))
                            .child(
                                div()
                                    .when(table, |label| label.w(scaled(160.)).flex_shrink_0())
                                    .child(field.label.clone()),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .when(table, |input| input.flex_1())
                                    .child(field.input.clone()),
                            ),
                    );
                }
                let mut actions = div().flex().justify_end().gap(scaled(8.)).child(
                    button(
                        "writer-form-apply",
                        if table { "OK" } else { "Apply" },
                        p,
                        ButtonVariant::Primary,
                    )
                    .on_click(cx.listener(|v, _, _, cx| v.submit_writer_form(cx))),
                );
                if table {
                    actions = actions.child(
                        button("writer-table-cancel", "Cancel", p, ButtonVariant::Ghost).on_click(
                            cx.listener(|v, _, window, cx| {
                                v.writer_popup = None;
                                v.writer_form_subscriptions.clear();
                                window.focus(&v.writer_focus);
                                cx.notify();
                            }),
                        ),
                    );
                }
                body = body.child(actions);
            }
            WriterPopup::Information { text, .. } => body = body.child(text.clone()),
        }
        let is_tabs = matches!(
            popup,
            WriterPopup::Tabs(_)
                | WriterPopup::Paragraph(_)
                | WriterPopup::Font(_)
                | WriterPopup::Find(_)
                | WriterPopup::PageSetup(_)
                | WriterPopup::Columns(_)
                | WriterPopup::TableProperties(_)
                | WriterPopup::Borders(_)
                | WriterPopup::Symbol(_)
                | WriterPopup::Field(_)
                | WriterPopup::Styles(_)
                | WriterPopup::Mailings(_)
        ) || matches!(popup, WriterPopup::Form {command,..} if command == "insert.table");
        // Distinct popups must not inherit the previous menu's scroll offset.
        // In particular, a narrow Symbol gallery scrolls before More Symbols
        // opens a taller, centered window.
        let popup_id: SharedString = match popup {
            WriterPopup::SymbolGallery => "writer-symbol-gallery".into(),
            WriterPopup::Menu { title, .. } => format!("writer-menu-{title}").into(),
            WriterPopup::Form { command, .. } => format!("writer-form-{command}").into(),
            _ => format!("writer-dialog-{title}").into(),
        };
        let panel = div()
            .id(popup_id)
            .key_context("WriterDialog")
            .occlude()
            .w(scaled(if matches!(popup, WriterPopup::Mailings(_)) {
                760.0
            } else if matches!(popup, WriterPopup::Styles(_)) {
                660.0
            } else if matches!(popup, WriterPopup::Field(_)) {
                652.0
            } else if matches!(popup, WriterPopup::Symbol(_)) {
                536.0
            } else if matches!(popup, WriterPopup::Borders(_)) {
                560.0
            } else if matches!(
                popup,
                WriterPopup::Paragraph(_)
                    | WriterPopup::Font(_)
                    | WriterPopup::Find(_)
                    | WriterPopup::PageSetup(_)
                    | WriterPopup::Columns(_)
                    | WriterPopup::TableProperties(_)
            ) {
                500.0
            } else if matches!(popup, WriterPopup::Tabs(_)) {
                440.0
            } else {
                320.0
            }))
            .max_w(relative(0.95))
            .when(is_tabs, |panel| panel.max_h(relative(0.9)))
            .when(!is_tabs, |panel| panel.max_h_full().min_h_0())
            .overflow_y_scroll()
            .p(scaled(16.0))
            .rounded(scaled(8.0))
            .border_1()
            .border_color(p.line)
            .bg(p.surface)
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .mb(scaled(12.0))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                    .child(
                        button("writer-popup-close", "Close", p, ButtonVariant::Ghost).on_click(
                            cx.listener(|v, _, window, cx| {
                                v.writer_popup = None;
                                v.writer_form_subscriptions.clear();
                                window.focus(&v.writer_focus);
                                cx.notify();
                            }),
                        ),
                    ),
            )
            .child(body);
        Some(if is_tabs {
            // The original Tabs window is a modal. Center it within the editor
            // and bound its scrollable card to that viewport, including on
            // short windows where the ribbon leaves little vertical space.
            div()
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .p(scaled(16.0))
                .child(panel)
                .into_any_element()
        } else {
            // Keep anchored ribbon menus inside the editor's remaining height.
            // A fixed max-height can put the last gallery rows below a short
            // window without creating a scrollable region.
            div()
                .absolute()
                .top(scaled(185.0))
                .bottom(scaled(8.0))
                .left(scaled(24.0))
                .w(scaled(320.0))
                .max_w(relative(0.95))
                .flex()
                .flex_col()
                .min_h_0()
                .child(panel.w_full())
                .into_any_element()
        })
    }
    pub(super) fn writer_other_ribbon(&mut self, p: Palette, cx: &mut Context<Self>) -> Div {
        let groups: Vec<(&str, Vec<(&str, &str, &str, bool)>)> = match self.ribbon_tab.as_str() {
            "Table Design" => vec![
                (
                    "Table Style Options",
                    vec![("Table Style Options", "table", "table.look", true)],
                ),
                (
                    "Table Styles",
                    vec![
                        ("Table Styles", "styles", "table.style", true),
                        ("New Table Style", "styles", "table.newStyle", false),
                        ("Modify Table Style", "styles", "table.modifyStyle", false),
                        ("Delete Table Style", "delete", "table.deleteStyle", false),
                        ("Shading", "shading", "table.shading", true),
                    ],
                ),
                (
                    "Borders",
                    vec![
                        ("Borders", "borders", "table.borders", true),
                        (
                            "Border Painter",
                            "borderPainter",
                            "table.borderPainter",
                            true,
                        ),
                    ],
                ),
            ],
            "Table Layout" => vec![
                (
                    "Table",
                    vec![
                        ("Select", "selectTable", "table.select", false),
                        ("View Gridlines", "gridlines", "table.viewGridlines", false),
                        ("Properties", "properties", "table.properties", false),
                    ],
                ),
                (
                    "Draw",
                    vec![
                        ("Draw Table", "drawTable", "table.draw", true),
                        ("Eraser", "eraser", "table.eraser", true),
                    ],
                ),
                (
                    "Rows & Columns",
                    vec![
                        ("Delete", "deleteTable", "table.delete", true),
                        ("Insert Above", "insertAbove", "table.insertRowAbove", true),
                        ("Insert Below", "insertBelow", "table.insertRowBelow", false),
                        ("Insert Left", "insertLeft", "table.insertColumnLeft", false),
                        (
                            "Insert Right",
                            "insertRight",
                            "table.insertColumnRight",
                            false,
                        ),
                    ],
                ),
                (
                    "Merge",
                    vec![
                        ("Merge Cells", "merge", "table.merge", false),
                        ("Split Cells", "splitCells", "table.split", false),
                        ("Split Table", "splitTable", "table.splitTable", false),
                    ],
                ),
                (
                    "Cell Size",
                    vec![
                        ("AutoFit", "autofit", "table.autofit", true),
                        ("Row Height", "rowHeight", "table.rowHeight", false),
                        ("Column Width", "columnWidth", "table.columnWidth", false),
                        (
                            "Distribute Rows",
                            "distributeRows",
                            "table.distributeRows",
                            false,
                        ),
                        (
                            "Distribute Columns",
                            "distributeCols",
                            "table.distributeColumns",
                            false,
                        ),
                    ],
                ),
                (
                    "Alignment",
                    vec![
                        ("Cell Alignment", "cellAlign", "table.cellAlign", true),
                        (
                            "Text Direction",
                            "textDirection",
                            "table.textDirection",
                            true,
                        ),
                        ("Cell Margins", "cellMargins", "table.cellMargins", true),
                    ],
                ),
                (
                    "Data",
                    vec![
                        ("Sort", "sort", "table.sort", true),
                        (
                            "Repeat Header Rows",
                            "repeatHeader",
                            "table.repeatHeader",
                            false,
                        ),
                        ("Convert to Text", "toText", "table.toText", false),
                        ("Formula", "formula", "table.formula", false),
                    ],
                ),
            ],
            "Picture Format" => vec![
                (
                    "Adjust",
                    vec![
                        ("Corrections", "picture", "picture.corrections", true),
                        ("Color", "picture", "picture.color", true),
                        ("Transparency", "picture", "picture.transparency", true),
                        ("Change", "picture", "ui.changePicture", false),
                        ("Reset", "picture", "picture.reset", false),
                    ],
                ),
                (
                    "Picture Styles",
                    vec![
                        ("Styles", "picture", "picture.style", true),
                        ("Border", "picture", "picture.border", true),
                    ],
                ),
                (
                    "Arrange",
                    vec![
                        ("Position", "position", "arrange.position", true),
                        ("Wrap Text", "wrapText", "arrange.wrap", true),
                        ("Rotate", "rotate", "arrange.rotate", false),
                        ("Align", "align", "arrange.align", false),
                        ("Group", "group", "arrange.group", false),
                    ],
                ),
                (
                    "Size",
                    vec![
                        ("Size", "picture", "picture.size", true),
                        ("Crop", "crop", "picture.crop", true),
                        ("Alt Text", "picture", "picture.altText", false),
                    ],
                ),
            ],
            "Shape Format" => vec![
                (
                    "Shape Styles",
                    vec![
                        ("Shape Fill", "shading", "shape.fill", true),
                        ("Shape Outline", "borders", "shape.outline", true),
                        ("Shape Effects", "effects", "shape.effects", true),
                    ],
                ),
                (
                    "Arrange",
                    vec![
                        ("Position", "position", "arrange.position", true),
                        ("Wrap Text", "wrapText", "arrange.wrap", true),
                        (
                            "Bring Forward",
                            "bringForward",
                            "arrange.bringForward",
                            false,
                        ),
                        (
                            "Send Backward",
                            "sendBackward",
                            "arrange.sendBackward",
                            false,
                        ),
                        ("Align", "align", "arrange.align", false),
                        ("Rotate", "rotate", "arrange.rotate", false),
                        ("Group", "group", "arrange.group", false),
                    ],
                ),
                (
                    "Size",
                    vec![
                        ("Size", "picture", "picture.size", true),
                        ("Rotation", "rotate", "arrange.rotation", true),
                    ],
                ),
            ],
            "File" => vec![
                (
                    "Document",
                    vec![
                        ("New", "new", "file.new", true),
                        ("Open", "open", "file.open", true),
                        ("Save", "save", "file.save", true),
                        ("Save As", "saveAs", "file.saveAs", true),
                    ],
                ),
                (
                    "Export",
                    vec![
                        ("PDF", "pdf", "file.exportPdf", true),
                        ("Print", "print", "file.print", true),
                    ],
                ),
                (
                    "Info",
                    vec![
                        ("Properties", "properties", "file.properties", true),
                        ("Options", "options", "file.options", true),
                    ],
                ),
            ],
            "Draw" => vec![
                (
                    "Drawing Tools",
                    vec![
                        ("Select", "select", "draw.select", true),
                        ("Lasso", "lasso", "draw.lasso", true),
                        ("Eraser", "eraser", "draw.eraser", true),
                        ("Pen", "pen", "draw.pen", true),
                        ("Pencil", "pencil", "draw.pencil", true),
                        ("Highlighter", "highlight", "draw.highlighter", true),
                    ],
                ),
                (
                    "Convert",
                    vec![
                        ("Ink to Shape", "inkToShape", "draw.inkToShape", true),
                        ("Ink to Math", "inkToMath", "draw.inkToMath", true),
                    ],
                ),
                (
                    "Insert",
                    vec![("Drawing Canvas", "canvas", "insert.canvas", true)],
                ),
                (
                    "Replay",
                    vec![("Ink Replay", "replay", "draw.replay", true)],
                ),
            ],
            "Design" => vec![
                ("Themes", vec![("Themes", "themes", "design.theme", true)]),
                (
                    "Document Formatting",
                    vec![
                        ("Style Set", "styles", "design.styleSet", true),
                        ("Colors", "colors", "design.themeColors", false),
                        ("Fonts", "fonts", "design.themeFonts", false),
                        (
                            "Paragraph Spacing",
                            "paraSpacing",
                            "design.paragraphSpacing",
                            false,
                        ),
                        ("Effects", "effectsDesign", "design.effects", false),
                        ("Set as Default", "setDefault", "design.setDefault", false),
                    ],
                ),
                (
                    "Page Background",
                    vec![
                        ("Watermark", "watermark", "design.watermark", true),
                        ("Page Color", "pageColor", "design.pageColor", true),
                        ("Page Borders", "pageBorders", "design.pageBorders", true),
                    ],
                ),
            ],
            "References" => vec![
                (
                    "Table of Contents",
                    vec![
                        ("Table of Contents", "toc", "references.toc", true),
                        ("Add Text", "addText", "references.addText", false),
                        ("Update Table", "updateTable", "references.updateToc", false),
                    ],
                ),
                (
                    "Footnotes",
                    vec![
                        ("Insert Footnote", "footnote", "references.footnote", true),
                        ("Insert Endnote", "endnote", "references.endnote", false),
                        (
                            "Next Footnote",
                            "nextFootnote",
                            "references.nextFootnote",
                            false,
                        ),
                        ("Show Notes", "showNotes", "references.notes", false),
                    ],
                ),
                (
                    "Research",
                    vec![("Researcher", "researcher", "references.researcher", true)],
                ),
                (
                    "Citations & Bibliography",
                    vec![
                        ("Insert Citation", "citation", "references.citation", true),
                        ("Manage Sources", "sources", "references.sources", false),
                        ("Style", "styles", "references.citationStyle", false),
                        (
                            "Bibliography",
                            "bibliography",
                            "references.bibliography",
                            false,
                        ),
                    ],
                ),
                (
                    "Captions",
                    vec![
                        ("Insert Caption", "caption", "references.caption", true),
                        (
                            "Insert Table of Figures",
                            "tableOfFigures",
                            "references.tableOfFigures",
                            false,
                        ),
                        ("Update Table", "update", "references.updateFigures", false),
                        (
                            "Cross-reference",
                            "crossRef",
                            "insert.crossReference",
                            false,
                        ),
                    ],
                ),
                (
                    "Index",
                    vec![
                        ("Mark Entry", "markEntry", "references.markEntry", true),
                        ("Insert Index", "index", "references.index", false),
                        ("Update Index", "update", "references.updateIndex", false),
                    ],
                ),
                (
                    "Table of Authorities",
                    vec![
                        (
                            "Mark Citation",
                            "markCitation",
                            "references.markCitation",
                            true,
                        ),
                        (
                            "Insert Table of Authorities",
                            "tableOfAuthorities",
                            "references.tableOfAuthorities",
                            false,
                        ),
                    ],
                ),
            ],
            "Mailings" => vec![
                (
                    "Create",
                    vec![
                        ("Envelopes", "envelope", "mailings.envelopes", true),
                        ("Labels", "labels", "mailings.labels", true),
                    ],
                ),
                (
                    "Start Mail Merge",
                    vec![
                        ("Start Mail Merge", "mailMerge", "mailings.start", true),
                        (
                            "Select Recipients",
                            "recipients",
                            "mailings.recipients",
                            true,
                        ),
                        (
                            "Edit Recipient List",
                            "editRecipients",
                            "mailings.editRecipients",
                            true,
                        ),
                    ],
                ),
                (
                    "Write & Insert Fields",
                    vec![
                        (
                            "Highlight Merge Fields",
                            "highlightFields",
                            "mailings.highlightFields",
                            true,
                        ),
                        (
                            "Address Block",
                            "addressBlock",
                            "mailings.addressBlock",
                            true,
                        ),
                        (
                            "Greeting Line",
                            "greetingLine",
                            "mailings.greetingLine",
                            true,
                        ),
                        (
                            "Insert Merge Field",
                            "mergeField",
                            "mailings.insertField",
                            true,
                        ),
                        ("Rules", "rules", "mailings.rules", false),
                        ("Match Fields", "matchFields", "mailings.matchFields", false),
                    ],
                ),
                (
                    "Preview Results",
                    vec![
                        ("Preview Results", "preview", "mailings.preview", true),
                        ("Previous Record", "previous", "mailings.previous", false),
                        ("Next Record", "next", "mailings.next", false),
                        ("Find Recipient", "find", "mailings.findRecipient", false),
                        (
                            "Check for Errors",
                            "checkErrors",
                            "mailings.checkErrors",
                            false,
                        ),
                    ],
                ),
                (
                    "Finish",
                    vec![("Finish & Merge", "finish", "mailings.finish", true)],
                ),
            ],
            "Zotero" => vec![
                (
                    "Citations",
                    vec![
                        (
                            "Add/Edit Citation",
                            "citation",
                            "ui.zotero.addEditCitation",
                            true,
                        ),
                        ("Add Note", "addNote", "ui.zotero.addNote", true),
                        (
                            "Move Past Citation",
                            "pastCitation",
                            "caret.pastCitation",
                            true,
                        ),
                    ],
                ),
                (
                    "Bibliography",
                    vec![(
                        "Add/Edit Bibliography",
                        "bibliography",
                        "ui.zotero.addEditBibliography",
                        true,
                    )],
                ),
                (
                    "Document",
                    vec![
                        ("Refresh", "update", "ui.zotero.refresh", true),
                        (
                            "Document Preferences",
                            "docPrefs",
                            "ui.zotero.setDocPrefs",
                            true,
                        ),
                        (
                            "Unlink Citations",
                            "unlinkCitations",
                            "ui.zotero.removeCodes",
                            true,
                        ),
                    ],
                ),
            ],
            "Help" => vec![
                ("Help", vec![("Help", "help", "help.about", true)]),
                (
                    "Agents",
                    vec![("Commands", "macros", "help.commands", true)],
                ),
            ],
            "Insert" => vec![
                (
                    "Pages",
                    vec![
                        ("Cover Page", "coverPage", "insert.coverPage", false),
                        ("Blank Page", "blankPage", "insert.blankPage", false),
                        ("Page Break", "pageBreak", "insert.pageBreak", false),
                    ],
                ),
                ("Tables", vec![("Table", "table", "insert.table", true)]),
                (
                    "Illustrations",
                    vec![
                        ("Pictures", "picture", "insert.picture", true),
                        ("Shapes", "shapes", "insert.shape", true),
                        ("Icons", "icons", "insert.icon", false),
                        ("SmartArt", "smartArt", "insert.smartArt", false),
                        ("Chart", "chart", "insert.chart", false),
                    ],
                ),
                (
                    "Links",
                    vec![
                        ("Link", "link", "insert.link", false),
                        ("Bookmark", "bookmark", "insert.bookmark", false),
                        (
                            "Cross-reference",
                            "crossRef",
                            "insert.crossReference",
                            false,
                        ),
                    ],
                ),
                (
                    "Comments",
                    vec![("Comment", "newComment", "review.newComment", true)],
                ),
                (
                    "Header & Footer",
                    vec![
                        ("Header", "header", "insert.header", true),
                        ("Footer", "footer", "insert.footer", true),
                        ("Page Number", "pageNumber", "insert.pageNumber", true),
                    ],
                ),
                (
                    "Text",
                    vec![
                        ("Text Box", "textBox", "insert.textBox", true),
                        ("Quick Parts", "quickParts", "insert.quickParts", false),
                        ("WordArt", "wordArt", "insert.wordArt", false),
                        ("Drop Cap", "dropCap", "insert.dropCap", false),
                        ("Signature Line", "signature", "insert.signatureLine", false),
                        ("Date & Time", "dateTime", "insert.dateTime", false),
                        ("Object", "object", "insert.object", false),
                    ],
                ),
                (
                    "Symbols",
                    vec![
                        ("Equation", "equation", "insert.equation", true),
                        ("Symbol", "symbol", "insert.symbol", true),
                    ],
                ),
            ],
            "Layout" => vec![
                (
                    "Page Setup",
                    vec![
                        ("Margins", "margins", "layout.margins", true),
                        ("Orientation", "orientation", "layout.orientation", true),
                        ("Size", "size", "layout.size", true),
                        ("Columns", "columns", "layout.columns", true),
                        ("Breaks", "breaks", "layout.break", false),
                        ("Line Numbers", "lineNumbers", "layout.lineNumbers", false),
                        ("Hyphenation", "hyphenation", "layout.hyphenation", false),
                    ],
                ),
                (
                    "Paragraph",
                    vec![
                        ("Indent", "indent", "para.indents", true),
                        ("Spacing", "lineSpacing", "para.spacing", true),
                    ],
                ),
                (
                    "Arrange",
                    vec![
                        ("Position", "position", "arrange.position", true),
                        ("Wrap Text", "wrapText", "arrange.wrap", true),
                        (
                            "Bring Forward",
                            "bringForward",
                            "arrange.bringForward",
                            false,
                        ),
                        (
                            "Send Backward",
                            "sendBackward",
                            "arrange.sendBackward",
                            false,
                        ),
                        (
                            "Selection Pane",
                            "selectionPane",
                            "arrange.selectionPane",
                            false,
                        ),
                        ("Align", "align", "arrange.align", false),
                        ("Group", "group", "arrange.group", false),
                        ("Rotate", "rotate", "arrange.rotate", false),
                    ],
                ),
            ],
            "Review" => vec![
                (
                    "Proofing",
                    vec![
                        ("Spelling & Grammar", "spelling", "review.spelling", true),
                        ("Thesaurus", "thesaurus", "review.thesaurus", false),
                        ("Word Count", "wordCount", "review.wordCount", false),
                    ],
                ),
                (
                    "Speech",
                    vec![("Read Aloud", "readAloud", "review.readAloud", true)],
                ),
                (
                    "Accessibility",
                    vec![(
                        "Check Accessibility",
                        "accessibility",
                        "file.accessibility",
                        true,
                    )],
                ),
                (
                    "Language",
                    vec![
                        ("Translate", "translate", "review.translate", true),
                        ("Language", "language", "review.language", true),
                    ],
                ),
                (
                    "Comments",
                    vec![
                        ("New Comment", "newComment", "review.newComment", true),
                        ("Delete", "deleteComment", "review.deleteComment", false),
                        ("Previous", "prevComment", "review.previousComment", false),
                        ("Next", "nextComment", "review.nextComment", false),
                        ("Show Comments", "showComments", "view.commentsPane", true),
                    ],
                ),
                (
                    "Tracking",
                    vec![
                        ("Track Changes", "trackChanges", "review.trackChanges", true),
                        ("Display for Review", "markup", "review.markup", false),
                        ("Reviewing Pane", "reviewingPane", "review.changes", false),
                    ],
                ),
                (
                    "Changes",
                    vec![
                        ("Accept", "accept", "review.accept", true),
                        ("Reject", "reject", "review.reject", true),
                        ("Previous", "prevChange", "review.previousChange", false),
                        ("Next", "nextChange", "review.nextChange", false),
                    ],
                ),
                (
                    "Compare",
                    vec![("Compare", "compare", "review.compare", true)],
                ),
                (
                    "Protect",
                    vec![
                        ("Block Authors", "blockAuthors", "review.blockAuthors", true),
                        ("Restrict Editing", "restrict", "review.restrict", true),
                    ],
                ),
                ("Ink", vec![("Hide Ink", "hideInk", "review.hideInk", true)]),
            ],
            "View" => vec![
                (
                    "Views",
                    vec![
                        ("Read Mode", "readMode", "view.readMode", true),
                        ("Print Layout", "printLayout", "view.printLayout", true),
                        ("Web Layout", "webLayout", "view.webLayout", true),
                        ("Outline", "outline", "view.outline", false),
                        ("Draft", "draft", "view.draft", false),
                    ],
                ),
                (
                    "Immersive",
                    vec![
                        ("Focus", "focus", "view.focus", true),
                        ("Immersive Reader", "immersive", "view.immersive", true),
                    ],
                ),
                (
                    "Page Movement",
                    vec![
                        ("Vertical", "vertical", "view.vertical", true),
                        ("Side to Side", "sideToSide", "view.sideToSide", true),
                    ],
                ),
                (
                    "Show",
                    vec![
                        ("Ruler", "ruler", "view.ruler", false),
                        ("Gridlines", "grid", "view.gridlines", false),
                        (
                            "Navigation Pane",
                            "navigation",
                            "view.navigationPane",
                            false,
                        ),
                    ],
                ),
                (
                    "Zoom",
                    vec![
                        ("Zoom", "zoom", "view.zoom", true),
                        ("100%", "zoom100", "view.zoom100", true),
                        ("Zoom In", "zoomIn", "view.zoomIn", false),
                        ("Zoom Out", "zoomOut", "view.zoomOut", false),
                        ("One Page", "onePage", "view.onePage", false),
                        (
                            "Multiple Pages",
                            "multiplePages",
                            "view.multiplePages",
                            false,
                        ),
                        ("Page Width", "pageWidth", "view.pageWidth", false),
                    ],
                ),
                (
                    "Dark Mode",
                    vec![("Switch Modes", "darkMode", "view.darkMode", true)],
                ),
                (
                    "Window",
                    vec![
                        ("New Window", "newWindow", "view.newWindow", true),
                        ("Arrange All", "arrangeAll", "view.arrangeAll", true),
                        ("Split", "split", "view.split", true),
                    ],
                ),
                ("Macros", vec![("Macros", "macros", "tools.macros", true)]),
            ],
            _ => Vec::new(),
        };
        let mut row = div().flex();
        for (group, controls) in groups {
            let mut content = div().flex().gap(scaled(3.0));
            let mut smalls = div().flex().flex_col();
            let mut small_count = 0;
            for (label, icon, id, big) in controls {
                let action = div()
                    .id(id)
                    .rounded(scaled(5.0))
                    .hover(move |s| s.bg(p.hover))
                    .on_click(cx.listener(move |v, _, w, cx| v.writer_control(id, w, cx)));
                if big {
                    content = content.child(
                        action
                            .w(scaled(70.0))
                            .h(scaled(78.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(scaled(4.0))
                            .text_center()
                            .text_size(scaled(11.5))
                            .child(writer_icon(icon, p.muted, p.accent, 30.0))
                            .child(label),
                    );
                } else {
                    smalls = smalls.child(
                        action
                            .h(scaled(26.0))
                            .flex()
                            .items_center()
                            .px(scaled(4.0))
                            .gap(scaled(4.0))
                            .text_size(scaled(11.5))
                            .whitespace_nowrap()
                            .child(writer_icon(icon, p.muted, p.accent, 18.0))
                            .child(label),
                    );
                    small_count += 1;
                    if small_count == 3 {
                        content = content.child(smalls);
                        smalls = div().flex().flex_col();
                        small_count = 0;
                    }
                }
            }
            if small_count > 0 {
                content = content.child(smalls);
            }
            row = row.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .h(scaled(96.0))
                    .px(scaled(7.0))
                    .border_r_1()
                    .border_color(p.line)
                    .child(content)
                    .child(
                        div()
                            .h(scaled(18.0))
                            .text_center()
                            .text_size(scaled(11.0))
                            .text_color(p.muted)
                            .child(group)
                            .when(group == "Page Setup", |caption| {
                                caption.relative().child(
                                    button("layout-page-setup-dialog", "", p, ButtonVariant::Ghost)
                                        .child(writer_icon("launcher", p.muted, p.accent, 14.))
                                        .absolute()
                                        .right_0()
                                        .bottom_0()
                                        .p_0()
                                        .w(scaled(18.))
                                        .h(scaled(18.))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.writer_open_page_setup(window, cx)
                                        })),
                                )
                            })
                            .when(group == "Paragraph", |caption| {
                                caption.relative().child(
                                    button("layout-paragraph-dialog", "", p, ButtonVariant::Ghost)
                                        .child(writer_icon("launcher", p.muted, p.accent, 14.))
                                        .absolute()
                                        .right_0()
                                        .bottom_0()
                                        .p_0()
                                        .w(scaled(18.))
                                        .h(scaled(18.))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.writer_open_paragraph(false, window, cx)
                                        })),
                                )
                            }),
                    ),
            );
        }
        row
    }
}
