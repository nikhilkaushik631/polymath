"""Copy license texts from embedded asset trees while preserving their provenance paths."""
from pathlib import Path
import shutil,sys
root=Path(__file__).resolve().parent.parent.parent
out=Path(sys.argv[1])
for name in ('reader','writer','sheets','slides','lightcraft'):
    repo=root/name
    for tree in ('assets','vendor','docs/brand','crates/fonts'):
        base=repo/tree
        if not base.exists():continue
        for p in base.rglob('*'):
            if p.is_file() and any(term in p.name.upper() for term in ('LICENSE','LICENCE','NOTICE','COPYING','OFL','ATTRIBUTION')) and p.stat().st_size<2_000_000:
                target=out/name/p.relative_to(repo);target.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(p,target)

# Font and PDF compatibility data bundled through Cargo carry their own license texts.
import hashlib,json,os,tomllib
suite=Path(__file__).resolve().parent.parent
lock=tomllib.loads((suite/'Cargo.lock').read_text())
registry=Path(os.environ.get('CARGO_HOME',str(Path.home()/'.cargo')))/'registry/src'
required={
 'iana-time-zone':['LICENSE-MIT','LICENSE-APACHE'],
 'jiff':['COPYING','UNLICENSE','LICENSE-MIT'],
 'jiff-tzdb':['COPYING','UNLICENSE','LICENSE-MIT'],
 'regress':['LICENSE-MIT','LICENSE-APACHE'],
 'encoding_rs':['LICENSE-APACHE','LICENSE-MIT','LICENSE-WHATWG','COPYRIGHT'],
 'wry':['LICENSE-MIT','LICENSE-APACHE'],
 'cssparser':['LICENSE'],
 'cssparser-macros':['LICENSE'],
 'cookie':['LICENSE-MIT','LICENSE-APACHE'],
 'dtoa':['LICENSE-MIT','LICENSE-APACHE'],
 'dtoa-short':['LICENSE'],
 'epaint_default_fonts':['fonts/UFL.txt','fonts/OFL.txt','fonts/Hack-Regular.txt','fonts/emoji-icon-font-mit-license.txt'],
 'hayro-cmap':['assets/LICENSE.txt','LICENSE-MIT','LICENSE-APACHE'],
}
for name,files in required.items():
    package=next(package for package in lock['package'] if package['name']==name)
    version=package['version']
    local_sources={
        'epaint_default_fonts':suite.parent/'framework/egui/crates/epaint_default_fonts',
        'hayro-cmap':suite.parent/'framework/craft-libs/vendor/hayro-cmap',
    }
    sources=([local_sources[name]] if 'source' not in package else list(registry.glob(f'*/{name}-{version}')))
    if not sources:raise SystemExit(f'Missing cached license sources for {name}-{version}; build the application before bundling.')
    for relative in files:
        source=sources[0]/relative
        target=out/'bundled-dependencies'/f'{name}-{version}'/relative
        target.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(source,target)

# The published Boa workspace crates omit their root license text. Retain the
# exact revision-pinned MIT alternative with lockfile and cached-VCS provenance.
boa_root = suite / 'packaging/licenses/boa'
boa_manifest = json.loads((boa_root / 'provenance.json').read_text())
boa_notice = (boa_root / 'LICENSE-MIT').read_bytes()
if (len(boa_notice) != boa_manifest['bytes']
        or hashlib.sha256(boa_notice).hexdigest() != boa_manifest['sha256']):
    raise SystemExit('Boa notice content differs from its pinned provenance.')
locked_boa = {p['name']: p for p in lock['package'] if p['name'].startswith('boa_')}
if set(locked_boa) != {p['name'] for p in boa_manifest['packages']}:
    raise SystemExit('Boa package set changed; review notice provenance.')
for recorded in boa_manifest['packages']:
    package = locked_boa[recorded['name']]
    if any(package[key] != recorded[key] for key in ('version', 'checksum')):
        raise SystemExit('Boa lockfile changed; refresh revision-pinned notices.')
    sources = list(registry.glob(f"*/{package['name']}-{package['version']}"))
    if len(sources) != 1:
        raise SystemExit('Boa cached notice provenance is unavailable.')
    vcs = json.loads((sources[0] / '.cargo_vcs_info.json').read_text())
    if (vcs['git']['sha1'] != boa_manifest['upstreamRevision']
            or vcs['path_in_vcs'] != recorded['pathInRepository']):
        raise SystemExit('Boa cached revision differs from pinned notice provenance.')
    target = out / 'bundled-dependencies' / f"{package['name']}-{package['version']}"
    target.mkdir(parents=True, exist_ok=True)
    (target / 'LICENSE-MIT').write_bytes(boa_notice)
shutil.copyfile(boa_root / 'provenance.json', out / 'boa-notice-provenance.json')

# Enabling eframe/system_fonts adds an on-demand system-font provider. Collect
# the locked registry closure of its non-epaint dependencies conservatively:
# Cargo.lock includes optional/other-platform branches, not just active Mac code.
# The existing platform collector supplies the local egui/provider root licenses.
# This path is file-only: never invoke Cargo, fetch a crate, or copy an OS font.
def locked_package(reference):
    parts = reference.split()
    matches = [p for p in lock['package'] if p['name'] == parts[0]
               and (len(parts) == 1 or p['version'] == parts[1])]
    if len(matches) != 1:
        raise SystemExit(f'Ambiguous or missing locked license dependency: {reference}')
    return matches[0]

provider = locked_package('egui_system_font_provider')
fallback_path = suite / 'packaging/licenses/system-font-fallbacks.json'
if fallback_path.stat().st_size > 65_536:
    raise SystemExit('System-font fallback manifest exceeds the reviewed size bound.')
fallback_entries = json.loads(fallback_path.read_text())['packages']
fallbacks = {(p['name'], p['version']): p for p in fallback_entries}
if len(fallbacks) != len(fallback_entries):
    raise SystemExit('Duplicate system-font license fallback mapping.')
font_roots = [d for d in provider.get('dependencies', []) if d.split()[0] != 'epaint']
pending = [locked_package(d) for d in font_roots]
closure = {}
while pending:
    package = pending.pop()
    key = (package['name'], package['version'])
    if key in closure:
        continue
    if len(closure) >= 256:
        raise SystemExit('System-font notice closure exceeds 256 packages; review the lockfile.')
    closure[key] = package
    pending.extend(locked_package(d) for d in package.get('dependencies', []))

font_manifest = {
    'scope': 'Locked non-epaint system-font dependency closure; includes optional and non-Mac branches.',
    'cargoLockSha256': hashlib.sha256((suite / 'Cargo.lock').read_bytes()).hexdigest(),
    'roots': font_roots,
    'localProvider': {
        'name': provider['name'], 'version': provider['version'],
        'licenses': ['egui/LICENSE-MIT', 'egui/LICENSE-APACHE'],
        'note': 'System font files remain installed OS resources and are not redistributed.',
    },
    'packages': [],
    'missingLicenseTexts': [],
}
font_bytes = 0
for (name, version), package in sorted(closure.items()):
    sources = sorted(registry.glob(f'*/{name}-{version}'))
    non_mac_branch = name.startswith(('windows', 'wasm-bindgen')) or name in (
        'js-sys', 'web-sys', 'r-efi', 'yeslogic-fontconfig-sys', 'dlib', 'pkg-config')
    if not sources and non_mac_branch:
        font_manifest['missingLicenseTexts'].append({
            'name': name, 'version': version, 'macPackagingBlocker': False,
            'reason': 'Non-Mac lockfile branch is not cached; no download attempted.'})
        font_manifest['packages'].append({
            'name': name, 'version': version, 'source': package.get('source'),
            'crateChecksum': package.get('checksum'), 'files': [], 'cached': False})
        continue
    if len(sources) != 1:
        raise SystemExit(f'Missing or ambiguous cached license source: {name}-{version}')
    source = sources[0]
    cargo_manifest = source / 'Cargo.toml'
    metadata = tomllib.loads(cargo_manifest.read_text())['package']
    candidates = {p for p in source.iterdir() if p.is_file() and p.name.upper().startswith(
        ('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', 'AUTHORS'))}
    if relative := metadata.get('license-file'):
        license_path = (source / relative).resolve()
        if not license_path.is_relative_to(source.resolve()) or not license_path.is_file():
            raise SystemExit(f'Invalid cached license-file for {name}-{version}: {relative}')
        candidates.add(license_path)
    entry = {
        'name': name, 'version': version, 'source': package.get('source'),
        'crateChecksum': package.get('checksum'), 'declaredLicense': metadata.get('license'),
        'cargoManifestSha256': hashlib.sha256(cargo_manifest.read_bytes()).hexdigest(),
        'files': [],
    }
    has_license = False
    for path in sorted(candidates):
        if path.is_symlink() or not path.resolve().is_relative_to(source.resolve()):
            raise SystemExit(f'Unsafe cached license path: {path}')
        size = path.stat().st_size
        if size > 2_000_000 or font_bytes + size > 8_000_000:
            raise SystemExit('System-font notices exceed the reviewed text-size bounds.')
        data = path.read_bytes()
        data.decode('utf-8')
        relative = Path('bundled-dependencies') / f'{name}-{version}' / path.relative_to(source)
        target = out / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        font_bytes += size
        entry['files'].append({'path': relative.as_posix(), 'bytes': size,
                               'sha256': hashlib.sha256(data).hexdigest()})
        has_license |= path.name.upper().startswith(('LICENSE', 'LICENCE', 'COPYING'))
    if not has_license and (fallback := fallbacks.get((name, version))):
        vcs_path = source / '.cargo_vcs_info.json'
        if not vcs_path.is_file() or vcs_path.stat().st_size > 16_384:
            raise SystemExit(f'Missing bounded upstream provenance for {name}-{version}')
        vcs = json.loads(vcs_path.read_text())
        revision = vcs.get('git', {}).get('sha1')
        notice = fallback['notice']
        expected_url = f'https://raw.githubusercontent.com/madsmtm/objc2/{revision}/LICENSE.md'
        if (fallback['crateChecksum'] != package.get('checksum')
                or fallback['upstreamRevision'] != revision
                or fallback['pathInRepository'] != vcs.get('path_in_vcs')
                or fallback['declaredLicense'] != metadata.get('license')
                or metadata.get('repository') != 'https://github.com/madsmtm/objc2'
                or notice['url'] != expected_url):
            raise SystemExit(f'Upstream notice provenance mismatch for {name}-{version}')
        notice_path = suite / notice['path']
        if (notice_path.is_symlink()
                or not notice_path.resolve().is_relative_to((suite / 'packaging/licenses').resolve())
                or notice_path.stat().st_size > 65_536):
            raise SystemExit(f'Invalid upstream notice path for {name}-{version}')
        data = notice_path.read_bytes()
        digest = hashlib.sha256(data).hexdigest()
        if len(data) != notice['bytes'] or digest != notice['sha256']:
            raise SystemExit(f'Upstream notice content mismatch for {name}-{version}')
        data.decode('utf-8')
        font_bytes += len(data)
        if font_bytes > 8_000_000:
            raise SystemExit('System-font notices exceed the reviewed text-size bounds.')
        relative = Path('bundled-dependencies') / f'{name}-{version}' / 'LICENSE.md'
        target = out / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        entry['files'].append({'path': relative.as_posix(), 'bytes': len(data), 'sha256': digest,
                               'provenance': 'revision-pinned upstream notice',
                               'url': notice['url'], 'upstreamRevision': revision})
        has_license = True
    if not has_license:
        # Published objc2-family crates currently omit their upstream texts;
        # an SPDX string or AUTHORS file alone is not a license-text substitute.
        missing = {'name': name, 'version': version,
                   'declaredLicense': metadata.get('license'),
                   'repository': metadata.get('repository'),
                   'macPackagingBlocker': not non_mac_branch,
                   'reason': 'Cached published crate has no license text; exact upstream text is required.'}
        vcs_path = source / '.cargo_vcs_info.json'
        if vcs_path.is_file() and vcs_path.stat().st_size <= 16_384:
            vcs = json.loads(vcs_path.read_text())
            missing['upstreamRevision'] = vcs.get('git', {}).get('sha1')
            missing['pathInRepository'] = vcs.get('path_in_vcs')
        font_manifest['missingLicenseTexts'].append(missing)
    font_manifest['packages'].append(entry)

manifest_path = out / 'system-font-dependencies.json'
manifest_path.parent.mkdir(parents=True, exist_ok=True)
manifest_path.write_text(json.dumps(font_manifest, indent=2) + '\n')
blockers = [p for p in font_manifest['missingLicenseTexts'] if p['macPackagingBlocker']]
if blockers:
    names = ', '.join(f"{p['name']}-{p['version']}" for p in blockers)
    raise SystemExit(f'Missing Mac system-font dependency license texts: {names}. '
                     f'Collection is incomplete; see {manifest_path}. No downloads were attempted.')
