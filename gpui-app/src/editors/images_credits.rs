//! Original embedded Lightcraft credits; optional names require recorded consent.
use serde_json::Value;
use std::sync::OnceLock;
#[derive(Clone)]
pub(super) struct Contributor {
    pub login: String,
    pub display: Option<String>,
    pub real: Option<String>,
    pub stats: Value,
}
pub(super) struct Credits {
    pub total: u64,
    pub people: Vec<Contributor>,
    pub models: Vec<Value>,
}
impl Contributor {
    pub fn name(&self, mode: u8) -> String {
        match mode {
            1 => self.display.clone(),
            2 => self.real.clone(),
            _ => None,
        }
        .unwrap_or_else(|| format!("@{}", self.login))
    }
}
pub(super) fn embedded() -> &'static Credits {
    static DATA: OnceLock<Credits> = OnceLock::new();
    DATA.get_or_init(|| {
        parse(
            include_str!("../../../../lightcraft/contributors/contributors.json"),
            include_str!("../../../../lightcraft/contributors/people.toml"),
        )
    })
}
fn parse(source: &str, consent: &str) -> Credits {
    let document: Value = serde_json::from_str(source).unwrap_or_default();
    let names: toml::Table = toml::from_str(consent).unwrap_or_default();
    let people = document["contributors"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|person| {
            let login = person["login"]
                .as_str()
                .filter(|s| !s.is_empty())?
                .to_owned();
            let entry = names
                .get("people")
                .and_then(|people| people.get(&login))
                .filter(|_| person["people_entry"].as_bool() == Some(true));
            let field = |name: &str| {
                entry
                    .and_then(|entry| entry.get(name))
                    .and_then(toml::Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_owned)
            };
            let synced = entry
                .and_then(|entry| entry.get("sync_github_name"))
                .and_then(toml::Value::as_bool)
                == Some(true);
            let display = field("display_name").or_else(|| {
                if synced {
                    person["github_name"]
                        .as_str()
                        .filter(|s| !s.trim().is_empty())
                        .map(str::to_owned)
                } else {
                    None
                }
            });
            Some(Contributor {
                login,
                display,
                real: field("real_name"),
                stats: person.clone(),
            })
        })
        .collect();
    Credits {
        total: document["commits"].as_u64().unwrap_or(0),
        people,
        models: document["models"].as_array().cloned().unwrap_or_default(),
    }
}
pub(super) fn sorted(data: &Credits, mode: u8, key: &str, ascending: bool) -> Vec<Contributor> {
    let mut people = data.people.clone();
    people.sort_by(|a, b| {
        let order = match key {
            "name" => a
                .name(mode)
                .to_lowercase()
                .cmp(&b.name(mode).to_lowercase()),
            "first_commit" | "last_commit" => a.stats[key]
                .as_str()
                .unwrap_or_default()
                .cmp(b.stats[key].as_str().unwrap_or_default()),
            "delta" => delta(a).cmp(&delta(b)),
            _ => a.stats[key]
                .as_u64()
                .unwrap_or(0)
                .cmp(&b.stats[key].as_u64().unwrap_or(0)),
        };
        (if ascending { order } else { order.reverse() })
            .then(a.login.to_lowercase().cmp(&b.login.to_lowercase()))
    });
    people
}
fn delta(person: &Contributor) -> i128 {
    i128::from(person.stats["lines_added"].as_u64().unwrap_or(0))
        - i128::from(person.stats["lines_deleted"].as_u64().unwrap_or(0))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_credits_names_require_verified_contributor_consent() {
        let data = parse(
            r#"{"contributors":[{"login":"yes","people_entry":true,"github_name":"Chosen display"},{"login":"no","people_entry":false,"github_name":"Unapproved name"}]}"#,
            "[people.yes]\nreal_name='Chosen real'\nsync_github_name=true\n[people.no]\nreal_name='Not verified'\nsync_github_name=true",
        );
        assert_eq!(data.people[0].name(1), "Chosen display");
        assert_eq!(data.people[0].name(2), "Chosen real");
        assert_eq!(data.people[1].name(1), "@no");
        assert_eq!(data.people[1].name(2), "@no");
    }
}
