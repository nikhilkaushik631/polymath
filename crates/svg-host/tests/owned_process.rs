//! Actual owned-child smoke. Synthetic inputs only; no source path, picker or network.
#[cfg(target_os = "macos")]
mod mac {
    use polymath_svg_host::{PreparedJob, Ticket, run_owned};
    use std::{path::Path, sync::Arc};
    fn ticket() -> Ticket {
        Ticket {
            instance: 20,
            revision: 4,
            generation: 1,
        }
    }
    fn source() -> String {
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"4\"><rect width=\"4\" height=\"4\" fill=\"red\"/></svg>".into()
    }
    #[test]
    fn actual_child_preview_and_png_reap_and_recover_after_malformed_input() {
        let exe = Path::new(env!("CARGO_BIN_EXE_polymath-svg-host"));
        let options = svg_core::Options {
            scale: 1,
            ..Default::default()
        };
        let job = PreparedJob::from_explicit_update(
            ticket(),
            "svg-tools",
            source(),
            options.clone(),
            640,
        )
        .unwrap();
        let result = run_owned(job, exe, Vec::new(), Arc::new(|| false)).unwrap();
        assert!(result.metrics.child_reaped);
        assert_eq!(
            (
                result.response.metadata.body_width,
                result.response.metadata.body_height
            ),
            (8, 4)
        );
        assert_eq!(&result.response.output[..4], &[255, 0, 0, 255]);
        assert_eq!(&result.response.output[28..32], &[0, 0, 0, 0]);
        let digest = result.response.metadata.svg_sha256;
        let job = PreparedJob::from_explicit_update(
            ticket(),
            "svg-tools",
            "<svg><g></svg>".into(),
            options.clone(),
            640,
        )
        .unwrap();
        assert_eq!(
            run_owned(job, exe, Vec::new(), Arc::new(|| false))
                .err()
                .unwrap()
                .class,
            "invalid-xml"
        );
        let job =
            PreparedJob::from_explicit_png_save(ticket(), "svg-tools", source(), options, digest)
                .unwrap();
        let result = run_owned(job, exe, Vec::new(), Arc::new(|| false)).unwrap();
        assert!(result.metrics.child_reaped);
        assert_eq!(&result.response.output[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(result.response.metadata.body_width, 8);
        assert!(result.response.bytes < 4096);
    }
    #[test]
    fn nested_use_expansion_rejects_in_child_before_render() {
        let mut source="<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"4\"><defs><g id=\"a0\"><rect width=\"1\" height=\"1\"/></g>".to_owned();
        for i in 1..19 {
            source.push_str(&format!(
                "<g id=\"a{i}\"><use href=\"#a{}\"/><use href=\"#a{}\"/></g>",
                i - 1,
                i - 1
            ));
        }
        source.push_str("</defs><use href=\"#a18\"/></svg>");
        let job = PreparedJob::from_explicit_update(
            ticket(),
            "svg-tools",
            source,
            svg_core::Options::default(),
            640,
        )
        .unwrap();
        let result = run_owned(
            job,
            Path::new(env!("CARGO_BIN_EXE_polymath-svg-host")),
            Vec::new(),
            Arc::new(|| false),
        );
        assert_eq!(result.err().unwrap().class, "reference-limit");
    }
    #[test]
    fn data_only_compute_uses_owned_worker_and_returns_typed_inspection() {
        use polymath_svg_host::{ComputeRequest, compute_owned};
        let request = ComputeRequest {
            route: "svg-inspector".into(),
            source: source(),
            options: svg_core::Options {
                scale: 1,
                ..Default::default()
            },
            preview_edge: 32,
        };
        let source_bytes = request.source.len();
        let result = compute_owned(
            ticket(),
            request,
            Path::new(env!("CARGO_BIN_EXE_polymath-svg-host")),
            Arc::new(|| false),
        )
        .unwrap();
        assert!(result.metrics.child_reaped);
        assert_eq!(
            result.response.metadata.inspection.source_bytes,
            source_bytes
        );
        assert_eq!(
            result
                .response
                .metadata
                .inspection
                .element_counts
                .get("rect"),
            Some(&1)
        );
        assert_eq!(result.response.output.len(), 8 * 4 * 4);
        assert_eq!(&result.response.output[..4], &[255, 0, 0, 255]);
        assert_eq!(&result.response.output[28..32], &[0, 0, 0, 0]);
    }
}
