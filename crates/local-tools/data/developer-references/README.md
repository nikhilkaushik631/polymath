# Offline Developer references

These factual registry snapshots support Polymath's local reference tools. No
network lookup occurs while searching or inspecting files. Registry dates and
checksums are recorded in `docs/testing/developer-reference-sources.json`.

- `http-status-codes.xml`, `http-fields.xml`, `media-types.xml`: complete IANA
  registry responses. IANA protocol registry facts are dedicated under CC0 1.0;
  see <https://www.iana.org/help/licensing-terms> and
  <https://creativecommons.org/publicdomain/zero/1.0/>. Linked RFC documents are
  not included or covered by this dedication.
- `mime-db.json`: factual type/extension associations from jshttp/mime-db commit
  `ba120a7f71bc8ab7d5299e88c0049063239029a7`, MIT. Preserve `LICENSE-mime-db`
  in source and distributed applications containing the normalized data.
- `supplements.json`: original Polymath descriptions, examples and categories.
  Examples are illustrative, not recommended production policies. The single
  `.py`/`text/x-python` convention is confirmed against CPython v3.13.0; no
  Python source or implementation is included.
- `http-status.json`, `http-headers.json`, `mime-types.json`: normalized arrays
  consumed by Rust. Reproduce with `python3 -B normalize.py`, without network
  access or dependencies. The full IANA type registry is combined with mime-db;
  extension aliases remain multiple alternatives, not a proof of file content.
  Official mixed-case IANA spellings are retained and compared case-insensitively.
  A mime-db row marked with historical IANA/Apache/nginx attribution is labelled
  as mime-db, distinct from membership in the current IANA snapshot.

Unassigned HTTP ranges and singleton unassigned entries are excluded. Reserved
unused entries and obsolete/temporary registrations retain explicit status.
Header direction and purpose are supplied for 59 common fields; other registered
fields explicitly defer semantics to their specification. Unregistered common
conventions are labelled separately. Registry URLs are references, not commands
or content to load automatically.

Refreshing data is an explicit maintainer action: fetch the registries, pin a
new mime-db commit and license, review changed status/lifecycle and associations,
regenerate arrays, update source hashes, and rerun behavioral/UI checks. Do not
silently refresh at application startup.
