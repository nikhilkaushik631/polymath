# Polymath SVG host

Owned, bounded local SVG worker supervision for native controls and data-only
computation. Public interfaces and lifecycle limits are documented in
[INTEGRATION.md](INTEGRATION.md); source hashes in [PROVENANCE.json](PROVENANCE.json).

All parent callers share one process-wide child permit. Rendering remains inside
the child; only typed metadata and bounded binary output cross the protocol.
The host owns explicit file/clipboard authority and successful output publication.

Original source is MIT OR Apache-2.0. Preserve the sibling SVG core/font notices
and exact locked serde/serde_json/sha2 dependency closure in package notices.
