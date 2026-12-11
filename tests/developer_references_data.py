#!/usr/bin/env python3
"""Independently check bundled reference facts against their retained sources.

This does not fetch registries or regenerate golden outputs from the Rust code.
Normalization is also rerun in a private temporary copy to detect stale arrays.
"""
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / 'crates/local-tools/data/developer-references'
NS = {'i': 'http://www.iana.org/assignments'}


def load(name):
    return json.loads((DATA / name).read_text())


def value(record, key):
    return record.findtext('i:' + key, default='', namespaces=NS).strip()


def main():
    provenance = json.loads((ROOT / 'docs/testing/developer-reference-sources.json').read_text())
    for source in provenance['sources'] + provenance['normalized']:
        path = (ROOT / source['path']).resolve(strict=True)
        assert path.is_relative_to(ROOT), 'Source path leaves repository'
        data = path.read_bytes()
        assert len(data) == source['bytes'], source['path']
        assert hashlib.sha256(data).hexdigest() == source['sha256'], source['path']

    statuses = {int(value(row, 'value')): value(row, 'description') for row in
                ET.parse(DATA / 'http-status-codes.xml').findall('.//i:record', NS)
                if value(row, 'value').isdigit() and value(row, 'description') != 'Unassigned'}
    actual_statuses = load('http-status.json')
    assert len({row['code'] for row in actual_statuses}) == len(actual_statuses)
    assert {row['code']: row['phrase'] for row in actual_statuses} == statuses

    headers = {value(row, 'value').lower(): value(row, 'status') for row in
               ET.parse(DATA / 'http-fields.xml').findall('.//i:record', NS)}
    actual_headers = {row['name'].lower(): row for row in load('http-headers.json')}
    assert len(actual_headers) == len(load('http-headers.json'))
    assert all(actual_headers[name]['status'] == status for name, status in headers.items())
    extra = set(actual_headers) - set(headers)
    assert extra == {'idempotency-key', 'x-request-id', 'x-forwarded-for', 'x-forwarded-proto'}
    assert all(actual_headers[name]['status'] in ('proposed', 'unregistered convention') for name in extra)

    media = set()
    for group in ET.parse(DATA / 'media-types.xml').findall('i:registry', NS):
        for row in group.findall('i:record', NS):
            name = value(row, 'file') or group.get('id', '') + '/' + value(row, 'name')
            if '/' in name and value(row, 'name'):
                media.add(name.lower())
    associations = load('mime-db.json')
    actual_media = {row['type'].lower(): row for row in load('mime-types.json')}
    assert len(actual_media) == len(load('mime-types.json')), 'Case-insensitive duplicate MIME type'
    assert set(actual_media) == media | {name.lower() for name in associations} | {'text/x-python'}
    for name, row in actual_media.items():
        assert re.fullmatch(r"[a-z0-9!#$&^_.+-]+/[a-z0-9!#$&^_.+-]+", name), name
        assert len(row['extensions']) == len(set(row['extensions'])), name
        if name in media:
            assert row['source'] == 'IANA', name
    for name, entry in associations.items():
        assert set(entry.get('extensions', [])) <= set(actual_media[name.lower()]['extensions']), name
    assert 'py' in actual_media['text/x-python']['extensions']

    # Test the maintainer's normalization command independently of working data.
    with tempfile.TemporaryDirectory(prefix='polymath-reference-normalization-') as temporary:
        clone = Path(temporary) / 'data'
        shutil.copytree(DATA, clone)
        result = subprocess.run(['python3', '-B', str(clone / 'normalize.py')],
                                check=True, capture_output=True, text=True, timeout=15)
        for name in ('http-status.json', 'http-headers.json', 'mime-types.json'):
            assert (clone / name).read_bytes() == (DATA / name).read_bytes(), name
    print(json.dumps({'status': 'passed', 'httpStatuses': len(statuses),
                      'registeredHeaders': len(headers), 'supplementalHeaders': sorted(extra),
                      'mediaTypes': len(actual_media), 'ianaMediaTypes': len(media),
                      'checks': ['provenance sizes and hashes', 'complete IANA status phrases',
                                 'all official header names/statuses plus explicit conventions',
                                 'complete MIME union and extension preservation',
                                 'valid unique media-type names', 'byte-identical offline regeneration']}))


if __name__ == '__main__':
    main()
