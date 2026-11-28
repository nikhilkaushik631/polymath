//! Original library navigation rows, built only from the retained catalog.
//! This never enumerates disk folders or reads another application's catalog.
use lightcraft_engine::catalog::{AlbumId, Catalog, FolderNode, KeywordNode};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum LibraryTarget {
    All,
    Recent,
    Picks,
    Deleted,
    Album(u64),
    Folder(String),
    Date(String),
    Keyword(String),
    Local(String),
}
impl Default for LibraryTarget {
    fn default() -> Self {
        Self::All
    }
}
#[derive(Clone)]
pub(super) struct LibraryRow {
    pub key: String,
    pub label: String,
    pub count: Option<usize>,
    pub depth: usize,
    pub icon: &'static str,
    pub target: Option<LibraryTarget>,
    pub expandable: bool,
    pub heading: bool,
}
#[derive(Default)]
pub(super) struct OrganizationState {
    pub target: LibraryTarget,
    pub collapsed: BTreeSet<String>,
    pub context: Option<String>,
    pub cache_revision: Option<u64>,
    pub rows: Vec<LibraryRow>,
}
impl OrganizationState {
    pub fn rows(&mut self, catalog: &Catalog) -> &[LibraryRow] {
        if self.cache_revision == Some(catalog.revision) {
            return &self.rows;
        }
        let mut rows = Vec::new();
        let total = catalog.photos().filter(|p| p.in_library()).count();
        let recent_filter =
            lightcraft_engine::LibrarySource::RecentlyAdded.to_filter(&Default::default(), catalog);
        let recent_count = catalog.query(&recent_filter, &Default::default()).len();
        for (key, label, icon, target, count) in [
            ("all", "All Photos", "images", LibraryTarget::All, total),
            (
                "recent",
                "Recently Added",
                "clock",
                LibraryTarget::Recent,
                recent_count,
            ),
            (
                "picks",
                "Picks",
                "flag",
                LibraryTarget::Picks,
                catalog
                    .photos()
                    .filter(|p| p.in_library() && p.flag == lightcraft_engine::catalog::Flag::Pick)
                    .count(),
            ),
            (
                "deleted",
                "Recently Deleted",
                "trash",
                LibraryTarget::Deleted,
                catalog.photos().filter(|p| p.deleted).count(),
            ),
        ] {
            rows.push(LibraryRow {
                key: key.into(),
                label: label.into(),
                count: Some(count),
                depth: 0,
                icon,
                target: Some(target),
                expandable: false,
                heading: false,
            });
        }
        self.heading("albums", "Albums", &mut rows);
        if !self.collapsed.contains("albums") {
            self.albums(catalog, None, 0, &mut rows, &mut BTreeSet::new());
        }
        self.heading("folders", "Folders", &mut rows);
        if !self.collapsed.contains("folders") {
            for folder in catalog.folder_tree() {
                self.folder(&folder, 0, &mut rows);
            }
        }
        self.heading("dates", "By Date", &mut rows);
        if !self.collapsed.contains("dates") {
            for year in catalog.date_groups() {
                let key = format!("date:{}", year.year);
                rows.push(LibraryRow {
                    key: key.clone(),
                    label: year.year.clone(),
                    count: Some(year.count),
                    depth: 0,
                    icon: "calendar",
                    target: Some(LibraryTarget::Date(year.year)),
                    expandable: !year.months.is_empty(),
                    heading: false,
                });
                if !self.collapsed.contains(&key) {
                    for (month, count) in year.months {
                        let key = format!("date:{month}");
                        rows.push(LibraryRow {
                            key: key.clone(),
                            label: month.clone(),
                            count: Some(count),
                            depth: 1,
                            icon: "calendar",
                            target: Some(LibraryTarget::Date(month.clone())),
                            expandable: true,
                            heading: false,
                        });
                        if !self.collapsed.contains(&key) {
                            for (day, count) in
                                year.days.iter().filter(|(day, _)| day.starts_with(&month))
                            {
                                rows.push(LibraryRow {
                                    key: format!("date:{day}"),
                                    label: day.clone(),
                                    count: Some(*count),
                                    depth: 2,
                                    icon: "calendar",
                                    target: Some(LibraryTarget::Date(day.clone())),
                                    expandable: false,
                                    heading: false,
                                });
                            }
                        }
                    }
                }
            }
        }
        self.heading("keywords", "Keywords", &mut rows);
        if !self.collapsed.contains("keywords") {
            for keyword in catalog.keyword_tree() {
                self.keyword(&keyword, 0, &mut rows);
            }
        }
        // Files explicitly opened in Local stay visible without silently importing
        // or browsing their neighbors. Albums retain the engine's library-only rule.
        let mut local = std::collections::BTreeMap::<String, usize>::new();
        for photo in catalog.photos().filter(|p| p.local && !p.deleted) {
            if let lightcraft_engine::catalog::Source::File { path } = &photo.source {
                if let Some(parent) = std::path::Path::new(path).parent() {
                    *local
                        .entry(parent.to_string_lossy().into_owned())
                        .or_default() += 1;
                }
            }
        }
        if !local.is_empty() {
            self.heading("local", "Local", &mut rows);
            if !self.collapsed.contains("local") {
                for (folder, count) in local {
                    rows.push(LibraryRow {
                        key: format!("local:{folder}"),
                        label: std::path::Path::new(&folder)
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| folder.clone()),
                        count: Some(count),
                        depth: 0,
                        icon: "folder",
                        target: Some(LibraryTarget::Local(folder)),
                        expandable: false,
                        heading: false,
                    });
                }
            }
        }
        self.rows = rows;
        self.cache_revision = Some(catalog.revision);
        &self.rows
    }
    fn heading(&self, key: &str, label: &str, rows: &mut Vec<LibraryRow>) {
        rows.push(LibraryRow {
            key: key.into(),
            label: label.into(),
            count: None,
            depth: 0,
            icon: "",
            target: None,
            expandable: true,
            heading: true,
        });
    }
    fn albums(
        &self,
        catalog: &Catalog,
        parent: Option<AlbumId>,
        depth: usize,
        rows: &mut Vec<LibraryRow>,
        visited: &mut BTreeSet<u64>,
    ) {
        if depth > 64 {
            return;
        }
        for album in catalog.album_children(parent) {
            if !visited.insert(album.id.0) {
                continue;
            }
            let key = format!("album:{}", album.id.0);
            rows.push(LibraryRow {
                key: key.clone(),
                label: album.name.clone(),
                count: (!album.folder).then(|| catalog.album_count(album.id)),
                depth,
                icon: if album.folder {
                    "folder"
                } else if album.is_smart() {
                    "sparkles"
                } else {
                    "images"
                },
                target: Some(LibraryTarget::Album(album.id.0)),
                expandable: album.folder,
                heading: false,
            });
            if album.folder && !self.collapsed.contains(&key) {
                self.albums(catalog, Some(album.id), depth + 1, rows, visited);
            }
        }
    }
    fn folder(&self, node: &FolderNode, depth: usize, rows: &mut Vec<LibraryRow>) {
        let key = format!("folder:{}", node.path);
        rows.push(LibraryRow {
            key: key.clone(),
            label: node.name.clone(),
            count: Some(node.count),
            depth,
            icon: "folder",
            target: node
                .selectable
                .then(|| LibraryTarget::Folder(node.path.clone())),
            expandable: !node.children.is_empty(),
            heading: false,
        });
        if depth < 64 && !self.collapsed.contains(&key) {
            for child in &node.children {
                self.folder(child, depth + 1, rows);
            }
        }
    }
    fn keyword(&self, node: &KeywordNode, depth: usize, rows: &mut Vec<LibraryRow>) {
        let key = format!("keyword:{}", node.path);
        rows.push(LibraryRow {
            key: key.clone(),
            label: node.name.clone(),
            count: Some(node.count),
            depth,
            icon: "tag",
            target: Some(LibraryTarget::Keyword(node.path.clone())),
            expandable: !node.children.is_empty(),
            heading: false,
        });
        if depth < 64 && !self.collapsed.contains(&key) {
            for child in &node.children {
                self.keyword(child, depth + 1, rows);
            }
        }
    }
    pub fn toggle(&mut self, key: String) {
        if !self.collapsed.remove(&key) {
            self.collapsed.insert(key);
        }
        self.cache_revision = None;
    }
}

impl LibraryTarget {
    pub fn apply(&self, session: &mut lightcraft_engine::Session) -> Result<(), String> {
        use lightcraft_engine::{Browse, LibrarySource};
        let mut filter = lightcraft_engine::catalog::Filter::default();
        filter.text = session.filter.text.clone();
        let params = match self {
            Self::All => serde_json::json!({"kind":"all"}),
            Self::Recent => serde_json::json!({"kind":"recentlyAdded"}),
            Self::Picks => serde_json::json!({"kind":"picks"}),
            Self::Deleted => serde_json::json!({"kind":"recentlyDeleted"}),
            Self::Album(id) => serde_json::json!({"kind":"album","id":id}),
            Self::Folder(path) => serde_json::json!({"kind":"libraryFolder","path":path}),
            Self::Date(date) => {
                filter.date = Some(date.clone());
                serde_json::json!({"kind":"all"})
            }
            Self::Keyword(keyword) => {
                filter.keyword = Some(keyword.clone());
                serde_json::json!({"kind":"all"})
            }
            Self::Local(path) => {
                session.filter = filter;
                session.source = LibrarySource::Folder;
                session.browse = Some(Browse {
                    path: path.clone(),
                    subfolders: false,
                });
                let visible = session.visible_cloned();
                if session.active().is_none_or(|id| !visible.contains(&id)) {
                    session.selection = visible
                        .first()
                        .map(|id| lightcraft_engine::Selection::single(*id))
                        .unwrap_or_default();
                }
                return Ok(());
            }
        };
        let old_filter = std::mem::replace(&mut session.filter, filter);
        match session.execute("library.source", &params) {
            Ok(_) => Ok(()),
            Err(error) => {
                session.filter = old_filter;
                Err(error.to_string())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lightcraft_engine::{
        Session,
        catalog::{Op, Photo, PhotoId, Source},
    };
    #[test]
    fn original_navigation_keeps_local_files_separate_and_album_membership_undoable() {
        let mut session = Session::new();
        let first = Photo::new(
            PhotoId(1),
            Source::File {
                path: "/synthetic/library/a.png".into(),
            },
            "a.png",
            "png",
            16,
            12,
            "2026-11-11T10:00:00Z",
        );
        let mut local = Photo::new(
            PhotoId(2),
            Source::File {
                path: "/synthetic/local/b.png".into(),
            },
            "b.png",
            "png",
            16,
            12,
            "2026-11-11T10:00:00Z",
        );
        local.local = true;
        session
            .catalog
            .apply(Op::Batch {
                ops: vec![
                    Op::AddPhoto {
                        photo: Box::new(first),
                    },
                    Op::AddPhoto {
                        photo: Box::new(local),
                    },
                ],
            })
            .unwrap();
        LibraryTarget::All.apply(&mut session).unwrap();
        assert_eq!(session.visible(), &[PhotoId(1)]);
        LibraryTarget::Local("/synthetic/local".into())
            .apply(&mut session)
            .unwrap();
        assert_eq!(session.visible(), &[PhotoId(2)]);
        LibraryTarget::All.apply(&mut session).unwrap();
        let result = session
            .execute(
                "album.create",
                &serde_json::json!({"name":"Selected","addSelected":true}),
            )
            .unwrap();
        let album = result["id"].as_u64().unwrap();
        LibraryTarget::Album(album).apply(&mut session).unwrap();
        assert_eq!(session.visible(), &[PhotoId(1)]);
        let mut nav = OrganizationState::default();
        assert!(
            nav.rows(&session.catalog)
                .iter()
                .any(|row| row.target == Some(LibraryTarget::Album(album)))
        );
        assert!(
            nav.rows(&session.catalog)
                .iter()
                .any(|row| row.target == Some(LibraryTarget::Local("/synthetic/local".into())))
        );
        session
            .execute("album.delete", &serde_json::json!({"id":album}))
            .unwrap();
        assert_eq!(session.catalog.photos().count(), 2);
        session.undo_step().unwrap();
        assert_eq!(
            session.catalog.album(AlbumId(album)).unwrap().photos,
            vec![PhotoId(1)]
        );
    }
}
