//! Original Presets column state and generation-cached virtual rows.
use super::*;
use lightcraft_engine::{Session, catalog::PhotoId};

#[derive(Clone)]
pub(super) struct AppliedPreset {
    pub id: String,
    pub amount: f64,
    selected: Vec<PhotoId>,
    active: Option<PhotoId>,
    commits: u64,
}
impl AppliedPreset {
    pub fn new(session: &Session, id: String, amount: f64) -> Self {
        Self {
            id,
            amount,
            selected: session.selection.ids.clone(),
            active: session.active(),
            commits: session.commits(),
        }
    }
    pub fn current(&self, session: &Session) -> bool {
        self.selected == session.selection.ids
            && self.active == session.active()
            && self.commits == session.commits()
            && session.interaction.is_none()
            && session.redo.is_empty()
            && session.undo.last().is_some_and(|entry| {
                session.presets.iter().any(|preset| {
                    preset.id == self.id && entry.label == format!("Preset: {}", preset.name)
                })
            })
    }
}
#[derive(Clone)]
pub(super) enum PresetRow {
    Group(String),
    Preset {
        id: String,
        name: String,
        favorite: bool,
    },
}
#[derive(Clone)]
pub(super) enum PresetContext {
    More,
    Group(String),
    Preset(String),
    Move(String),
}
#[derive(Clone)]
pub(super) enum PresetAction {
    Create,
    Rename(String),
    Move(String),
}
pub(super) struct PresetDialog {
    pub action: PresetAction,
    pub name: Entity<TextInput>,
    pub group: Entity<TextInput>,
    pub groups: BTreeSet<String>,
    pub focus: FocusHandle,
    pub needs_focus: bool,
    pub subscriptions: Vec<Subscription>,
    pub error: String,
}
pub(super) struct PresetsUi {
    pub open: bool,
    pub thumbs: bool,
    pub collapsed: BTreeSet<String>,
    pub context: Option<PresetContext>,
    pub dialog: Option<PresetDialog>,
    pub applied: Option<AppliedPreset>,
    pub picking: bool,
    pub job: Option<Arc<AtomicBool>>,
    pub list: ListState,
    cache: Option<(u64, BTreeSet<String>, bool, bool)>,
    rows: Arc<Vec<PresetRow>>,
}
impl Default for PresetsUi {
    fn default() -> Self {
        Self {
            open: false,
            thumbs: false,
            collapsed: BTreeSet::new(),
            context: None,
            dialog: None,
            applied: None,
            picking: false,
            job: None,
            list: ListState::new(0, ListAlignment::Top, scaled(300.)),
            cache: None,
            rows: Arc::new(vec![]),
        }
    }
}
impl PresetsUi {
    pub fn rows(&mut self, session: &Session) -> Arc<Vec<PresetRow>> {
        let key = (
            session.presets.generation(),
            self.collapsed.clone(),
            self.thumbs,
            session.active().is_some(),
        );
        if self.cache.as_ref() != Some(&key) {
            let mut groups: BTreeMap<String, Vec<PresetRow>> = BTreeMap::new();
            for preset in &session.presets {
                groups
                    .entry(preset.group.clone())
                    .or_default()
                    .push(PresetRow::Preset {
                        id: preset.id.clone(),
                        name: preset.name.clone(),
                        favorite: preset.favorite,
                    });
            }
            let mut rows = vec![];
            for (name, items) in groups {
                rows.push(PresetRow::Group(name.clone()));
                if !self.collapsed.contains(&name) {
                    rows.extend(items);
                }
            }
            self.list.splice(0..self.list.item_count(), rows.len());
            self.rows = Arc::new(rows);
            self.cache = Some(key);
        }
        self.rows.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::AppliedPreset;
    use lightcraft_engine::Session;
    use serde_json::json;

    #[test]
    fn preset_amount_may_replace_only_its_own_latest_undo_with_unchanged_selection() {
        let mut session = Session::with_demo();
        let photo = session.catalog.photos().next().unwrap().id;
        session
            .execute("library.select", &json!({"ids":[photo.0],"active":photo.0}))
            .unwrap();
        let id = session.presets.iter().next().unwrap().id.clone();
        session
            .execute("preset.apply", &json!({"id":id,"amount":100}))
            .unwrap();
        let applied = AppliedPreset::new(&session, id, 100.);
        assert!(applied.current(&session));
        session
            .execute(
                "develop.set",
                &json!({"control":"light.exposure","value":1.25}),
            )
            .unwrap();
        assert!(
            !applied.current(&session),
            "An intervening edit must never be undone by the Amount slider"
        );
        session.execute("edit.undo", &json!({})).unwrap();
        assert!(
            !applied.current(&session),
            "Redo/history changes invalidate the saved replacement permission"
        );
        session.selection.ids.clear();
        assert!(!applied.current(&session));
    }
}
