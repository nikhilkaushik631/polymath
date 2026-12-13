//! Consolidated entry points retain the original core contracts and current work.
use super::*;

#[test]
fn utilities_redesign_consolidated_routes_match_original_outputs() {
    let camel = Parameters::from([("case".into(), "camelCase".into())]);
    for (input, expected) in [
        ("hello-world_HTTP_server", "helloWorldHttpServer"),
        ("Crème brûlée", "crèmeBrûlée"),
        ("straße_über", "straßeÜber"),
        ("東京_大阪", "東京大阪"),
        ("", ""),
    ] {
        let original = core::run("camel-case", input, &Parameters::new()).unwrap();
        let canonical = core::run("case-converter", input, &camel).unwrap();
        assert_eq!(canonical, original, "camelCase parity for {input:?}");
        assert_eq!(canonical.text, expected);
    }

    for (name, delimiter) in [
        ("Comma", ','),
        ("Tab", '\t'),
        ("Semicolon", ';'),
        ("Pipe", '|'),
    ] {
        let input = format!(
            "id{delimiter}name{delimiter}note{delimiter}formula\r\n001{delimiter}Zoë 東京{delimiter}\"first{delimiter} \"\"quoted\"\"\nsecond\"{delimiter}=SUM(A1:A2)\r\n"
        );
        let original = core::run(
            "csv-formatter",
            &input,
            &Parameters::from([("delimiter".into(), name.into())]),
        )
        .unwrap();
        let canonical = core::run(
            "csv-delimiter-converter",
            &input,
            &Parameters::from([
                ("delimiter".into(), name.into()),
                ("output_delimiter".into(), name.into()),
            ]),
        )
        .unwrap();
        assert_eq!(canonical, original, "formatting parity for {name}");
        assert_eq!(canonical.text, input.replace("\r\n", "\n"));
        assert!(canonical.text.contains("001"));
        assert!(canonical.text.contains("=SUM(A1:A2)"));
    }

    // Both historical formatters default to commas when no parameters are set.
    let csv = "id,name,note,formula\r\n001,Zoë,\"first, \"\"quoted\"\"\nsecond\",=1+2\r\n";
    assert_eq!(
        core::run("csv-formatter", csv, &Parameters::new()).unwrap(),
        core::run("csv-delimiter-converter", csv, &Parameters::new()).unwrap(),
    );
    let tsv = core::run("csv-to-tsv", csv, &Parameters::new()).unwrap();
    assert_eq!(
        tsv,
        core::run(
            "csv-delimiter-converter",
            csv,
            &Parameters::from([
                ("delimiter".into(), "Comma".into()),
                ("output_delimiter".into(), "Tab".into()),
            ])
        )
        .unwrap()
    );
    let restored = core::run("tsv-to-csv", &tsv.text, &Parameters::new()).unwrap();
    assert_eq!(
        restored,
        core::run(
            "csv-delimiter-converter",
            &tsv.text,
            &Parameters::from([
                ("delimiter".into(), "Tab".into()),
                ("output_delimiter".into(), "Comma".into()),
            ])
        )
        .unwrap()
    );
    assert_eq!(restored.text, csv.replace("\r\n", "\n"));
}

#[test]
fn utilities_redesign_duplicate_entries_cannot_replace_retained_json_work() {
    let mut state = Utilities::default();
    state.select("json-formatter").unwrap();
    let input = r#"{"retained":"Zoë 東京","id":"001"}"#;
    state.set_input(input.into(), Parameters::new()).unwrap();
    let output = core::run("json-formatter", input, &Parameters::new()).unwrap();
    state.sessions.get_mut("json-formatter").unwrap().output = Some(output.clone());
    let revision = state.sessions["json-formatter"].revision;
    let parameters = state.sessions["json-formatter"].parameters.clone();
    let unsaved = state.sessions["json-formatter"].unsaved;
    let recent = state.preferences.recent.clone();
    for id in ["camel-case", "csv-formatter", "csv-to-tsv", "tsv-to-csv"] {
        assert!(
            core::find(id).is_some(),
            "shared algorithm remains available: {id}"
        );
        assert!(available_tool(id).is_none(), "duplicate lookup: {id}");
        assert!(
            !available_tools().any(|tool| tool.id == id),
            "duplicate listing: {id}"
        );
        assert!(
            state.select(id).is_err(),
            "direct selection must refuse {id}"
        );
        assert_eq!(state.selected, Some("json-formatter"));
        assert_eq!(state.sessions.len(), 1);
        assert_eq!(state.current_input(), input);
        let session = &state.sessions["json-formatter"];
        assert_eq!(session.parameters, parameters);
        assert_eq!(session.output, Some(output.clone()));
        assert_eq!(session.revision, revision);
        assert_eq!(session.unsaved, unsaved);
        assert_eq!(state.preferences.recent, recent);
    }
    assert_eq!(
        core::tools().count(),
        291,
        "consolidation must not delete core algorithms"
    );
    for id in ["case-converter", "csv-delimiter-converter"] {
        assert!(available_tools().any(|tool| tool.id == id));
        state.select(id).unwrap();
        assert_eq!(state.selected, Some(id));
    }
    state.select("json-formatter").unwrap();
    assert_eq!(state.current_input(), input);
    assert_eq!(state.sessions["json-formatter"].output, Some(output));
    assert_eq!(available_tools().count(), 67);

    let mut restored = Utilities::default();
    restored.restore_preferences(Preferences {
        favorites: [
            "camel-case",
            "case-converter",
            "csv-formatter",
            "csv-to-tsv",
            "tsv-to-csv",
            "json-formatter",
            "sort-lines",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        recent: [
            "tsv-to-csv",
            "camel-case",
            "csv-formatter",
            "json-formatter",
            "csv-to-tsv",
            "case-converter",
            "sort-lines",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    });
    assert_eq!(
        restored.preferences.favorites,
        [
            "case-converter",
            "csv-delimiter-converter",
            "json-formatter"
        ]
    );
    assert_eq!(
        restored.preferences.recent,
        [
            "csv-delimiter-converter",
            "case-converter",
            "json-formatter"
        ]
    );
    for (query, canonical) in [
        ("camelcase", "case-converter"),
        ("camel-case", "case-converter"),
        ("CSV Formatter", "csv-delimiter-converter"),
        ("csv-formatter", "csv-delimiter-converter"),
        ("csv-to-tsv", "csv-delimiter-converter"),
        ("tsv-to-csv", "csv-delimiter-converter"),
    ] {
        restored.query = query.into();
        let matches = restored.filtered_tools();
        assert_eq!(
            matches.iter().filter(|tool| tool.id == canonical).count(),
            1,
            "alias search must expose one canonical card: {query}"
        );
        assert!(matches.iter().all(|tool| {
            !["camel-case", "csv-formatter", "csv-to-tsv", "tsv-to-csv"].contains(&tool.id)
        }));
    }
}
