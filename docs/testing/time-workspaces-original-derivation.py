#!/usr/bin/env python3
"""Structural projection of frozen independent goldens, never a result oracle."""
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SOURCE_SHA = 'f25776e22107011da93cfa0b7fbd774e51765f6a620352fe11a32708c2fa58ea'
source = ROOT / 'fixturesproposal.json'
raw = source.read_bytes()
assert hashlib.sha256(raw).hexdigest() == SOURCE_SHA, 'Frozen independent fixtures changed'
frozen = json.loads(raw)
assert len(frozen['cases']) == 106 and len(frozen['stateCases']) == 22
cases = []
rename = {'sourceZone': 'source_zone', 'zone': 'zone', 'reference': 'reference',
          'disambiguation': 'disambiguation', 'mode': 'mode', 'label': 'label'}
for index, case in enumerate(frozen['cases']):
    request = case['request']
    assert set(request) <= set(rename) | {'target', 'local', 'zones'}
    params = {}
    for key, value in request.items():
        if key in rename:
            assert isinstance(value, str)
            params[rename[key]] = value
        elif key == 'zones':
            assert all(isinstance(zone, str) and ',' not in zone for zone in value)
            params['zones'] = ','.join(value)
    item = {'name': case['name'], 'id': case['id'],
            'input': request.get('target', request.get('local', '')), 'parameters': params,
            'expectedExtension': 'json', 'expected': {'type': 'json', 'value': case['expected']},
            'frozenSource': {'group': 'cases', 'index': index}}
    # No spelling, numeric type or expected-value transformation is allowed.
    assert item['expected']['value'] == case['expected']
    cases.append(item)

config_keys = {'minutes': 'minutes', 'seconds': 'seconds', 'focusMinutes': 'focus_minutes',
               'shortMinutes': 'short_minutes', 'longMinutes': 'long_minutes', 'sound': 'sound'}
def parameter(value):
    if isinstance(value, bool):
        return 'true' if value else 'false'
    assert isinstance(value, int) and value >= 0
    return str(value)
def pointer(text):
    return text.replace('~', '~0').replace('/', '~1')
def project_subset(fields, path, expected):
    # Frozen lifecycle matching treats objects as partial recursive checkpoints,
    # but arrays/scalars as exact. Do not demand absence of additional object
    # fields such as exact-nanosecond progress alongside millisecond values.
    if isinstance(expected, dict):
        for key, value in expected.items():
            project_subset(fields, path + '/' + pointer(key), value)
    else:
        fields[path] = expected
for index, case in enumerate(frozen['stateCases']):
    params = {'mode': case['mode']}
    config = case.get('config', {})
    assert set(config) <= set(config_keys) | {'presetMinutes'}
    for key, value in config.items():
        if key == 'presetMinutes':
            assert 'minutes' not in config and 'seconds' not in config
            assert value in [1, 3, 5, 10, 15, 30, 60]
            params.update(minutes=str(value), seconds='0')
        else:
            params[config_keys[key]] = parameter(value)
    steps = [{k: v for k, v in step.items() if k != 'expected'} for step in case['steps']]
    fields = {}
    for position, step in enumerate(case['steps']):
        project_subset(fields, f'/snapshots/{position}', step.get('expected', {}))
    # timing.run also returns the final state at its top level. Reuse exactly the
    # independently authored final checkpoint, rather than constructing a full
    # snapshot from implementation defaults.
    if case['steps']:
        project_subset(fields, '', case['steps'][-1].get('expected', {}))
    cases.append({'name': case['name'], 'id': 'stopwatch',
                  'input': json.dumps(steps, ensure_ascii=False, separators=(',', ':')),
                  'parameters': params, 'expectedExtension': 'json',
                  'expected': {'type': 'json_fields', 'fields': fields},
                  'frozenSource': {'group': 'stateCases', 'index': index,
                                   'expectedSnapshotCount': len(steps)}})

out = {'schemaVersion': 1, 'status': 'artifact-only-derived-runtime-catalogue-not-registered',
       'provenance': {'source': 'fixturesproposal.json', 'sha256': SOURCE_SHA,
                      'method': '106 exact JSON expectations copied unchanged;22 trace checkpoints recursively projected to JSON-pointer leaves. Objects remain partial; arrays and scalar values remain exact, matching frozen lifecycle subset semantics. Only request keys and transport are mapped.',
                      'presetMapping': 'presetMinutes becomes minutes plus seconds=0, preserving the frozen selected duration.',
                      'excluded': 'Seven initialization fixtures and57 rejection proposals remain in original file; not silently claimed covered by this runtime projection.',
                      'applicationExecution': False}, 'cases': cases, 'invalidCases': []}
assert len(cases) == 128
path = ROOT / 'utilities-time-tools.json'
path.write_text(json.dumps(out, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
report = {'status': 'structural-derivation-only-not-executed', 'cases': 128,
          'exactComputations': 106, 'partialTraceCases': 22,
          'traceCheckpoints': sum(len(x['steps']) for x in frozen['stateCases']),
          'expectedFieldAssertions': sum(len(x['expected'].get('fields', {})) for x in cases),
          'sourceSHA256': SOURCE_SHA, 'generatorSHA256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
          'catalogueSHA256': hashlib.sha256(path.read_bytes()).hexdigest(),
          'bytes': len(path.read_bytes()),
          'rawFixtureUnchanged': hashlib.sha256(source.read_bytes()).hexdigest() == SOURCE_SHA}
(ROOT / 'runtime-catalogue-derivation.json').write_text(json.dumps(report, indent=2) + '\n')
print(json.dumps(report))
