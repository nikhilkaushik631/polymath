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
 'dom_query':['LICENSE'],
 'html5ever':['LICENSE-MIT','LICENSE-APACHE'],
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

# The source formatter activates dom_query's parser/selector closure. Collect
# locked build/optional/platform branches conservatively, without invoking Cargo
# or downloading anything. The selectors crate omits its MPL license file, so
# its explicitly recorded fallback is canonical text from cached cssparser—not
# an invented claim that selectors published that file.
markup_pending = [locked_package('dom_query')]
markup_closure = {}
while markup_pending:
    package = markup_pending.pop()
    key = (package['name'], package['version'])
    if key in markup_closure:
        continue
    if len(markup_closure) >= 128:
        raise SystemExit('Markup notice closure exceeds 128 packages; review the lockfile.')
    markup_closure[key] = package
    markup_pending.extend(locked_package(d) for d in package.get('dependencies', []))

markup_provenance_path = suite / 'packaging/licenses/markup/provenance.json'
if (markup_provenance_path.is_symlink()
        or markup_provenance_path.stat().st_size > 65_536):
    raise SystemExit('Markup fallback provenance is not a bounded regular file.')
markup_provenance = json.loads(markup_provenance_path.read_text())
selector_pin = markup_provenance['package']
license_pin = markup_provenance['licenseText']
canonical_path = suite / license_pin['path']
if (canonical_path.is_symlink()
        or not canonical_path.resolve().is_relative_to((suite / 'packaging/licenses/markup').resolve())
        or canonical_path.stat().st_size > 65_536):
    raise SystemExit('Invalid canonical MPL notice path.')
canonical_mpl = canonical_path.read_bytes()
if (len(canonical_mpl) != license_pin['bytes']
        or hashlib.sha256(canonical_mpl).hexdigest() != license_pin['sha256']):
    raise SystemExit('Canonical MPL notice differs from its pinned provenance.')
canonical_mpl.decode('utf-8')
source_pin = license_pin['sourcePackage']
source_package = locked_package(f"{source_pin['name']} {source_pin['version']}")
if source_package.get('checksum') != source_pin['crateChecksum']:
    raise SystemExit('Canonical MPL source package changed; refresh notice provenance.')
source_roots = sorted(registry.glob(f"*/{source_pin['name']}-{source_pin['version']}"))
if len(source_roots) != 1:
    raise SystemExit('Canonical MPL cached source package is missing or ambiguous.')
source_notice = source_roots[0] / source_pin['relativePath']
if (source_notice.is_symlink()
        or not source_notice.resolve().is_relative_to(source_roots[0].resolve())
        or source_notice.stat().st_size > 65_536
        or source_notice.read_bytes() != canonical_mpl):
    raise SystemExit('Canonical MPL cached source text differs from reviewed provenance.')

markup_manifest = {
    'scope': 'Locked dom_query dependency closure; includes build, optional and non-Mac branches.',
    'cargoLockSha256': hashlib.sha256((suite / 'Cargo.lock').read_bytes()).hexdigest(),
    'roots': ['dom_query'],
    'packages': [],
    'totalNoticeBytes': 0,
}
markup_bytes = 0
markup_files = 0

def write_markup_notice(relative, data):
    global markup_bytes, markup_files
    if (relative.is_absolute() or '..' in relative.parts
            or len(data) > 2_000_000 or markup_bytes + len(data) > 8_000_000
            or markup_files >= 512):
        raise SystemExit('Markup notices exceed reviewed path, file-count or byte bounds.')
    data.decode('utf-8')
    target = out / relative
    if target.is_symlink() or (target.exists() and target.read_bytes() != data):
        raise SystemExit(f'Conflicting existing bundled notice: {relative}')
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)
    markup_bytes += len(data)
    markup_files += 1
    return {'path': relative.as_posix(), 'bytes': len(data),
            'sha256': hashlib.sha256(data).hexdigest()}

def write_generated_markup_manifest(data):
    """Refresh only derived metadata; license/provenance texts remain immutable."""
    import stat, uuid
    global markup_bytes, markup_files
    if (len(data) > 2_000_000 or markup_bytes + len(data) > 8_000_000
            or markup_files >= 512):
        raise SystemExit('Generated markup manifest exceeds reviewed byte or file-count bounds.')
    data.decode('utf-8')
    name = 'markup-dependencies.json'
    temporary = f'.markup-dependencies-{uuid.uuid4().hex}.tmp'
    # Anchor all operations to the opened destination directory. Never follow
    # an existing final symlink or overwrite the inode of a hard-linked file.
    directory = os.open(out, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    created = False
    try:
        def validate_existing():
            try:
                existing = os.stat(name, dir_fd=directory, follow_symlinks=False)
            except FileNotFoundError:
                return
            if not stat.S_ISREG(existing.st_mode) or existing.st_size > 2_000_000:
                raise SystemExit('Generated markup manifest destination must be a bounded regular file, not a symlink.')
        validate_existing()
        descriptor = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW,
                             0o644, dir_fd=directory)
        created = True
        with os.fdopen(descriptor, 'wb') as stream:
            stream.write(data)
            stream.flush()
            os.fsync(stream.fileno())
        validate_existing()
        os.replace(temporary, name, src_dir_fd=directory, dst_dir_fd=directory)
        created = False
    finally:
        if created:
            os.unlink(temporary, dir_fd=directory)
        os.close(directory)
    markup_bytes += len(data)
    markup_files += 1

for (name, version), package in sorted(markup_closure.items()):
    sources = sorted(registry.glob(f'*/{name}-{version}'))
    if len(sources) != 1:
        raise SystemExit(f'Missing or ambiguous cached markup license source: {name}-{version}')
    source = sources[0]
    manifest_file = source / 'Cargo.toml'
    if manifest_file.is_symlink() or manifest_file.stat().st_size > 2_000_000:
        raise SystemExit(f'Invalid cached markup manifest: {name}-{version}')
    metadata = tomllib.loads(manifest_file.read_text())['package']
    if metadata['name'] != name or metadata['version'] != version:
        raise SystemExit(f'Markup cache metadata does not match lockfile: {name}-{version}')
    candidates = {p for p in source.iterdir() if p.is_file() and p.name.upper().startswith(
        ('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', 'COPYRIGHT', 'AUTHORS'))}
    if relative := metadata.get('license-file'):
        notice_path = (source / relative).resolve()
        if not notice_path.is_relative_to(source.resolve()) or not notice_path.is_file():
            raise SystemExit(f'Invalid markup license-file metadata: {name}-{version}')
        candidates.add(notice_path)
    entry = {
        'name': name, 'version': version, 'source': package.get('source'),
        'crateChecksum': package.get('checksum'), 'declaredLicense': metadata.get('license'),
        'cargoManifestSha256': hashlib.sha256(manifest_file.read_bytes()).hexdigest(),
        'files': [],
    }
    has_license = False
    for notice_path in sorted(candidates):
        if (notice_path.is_symlink()
                or not notice_path.resolve().is_relative_to(source.resolve())
                or notice_path.stat().st_size > 2_000_000):
            raise SystemExit(f'Unsafe or oversized cached markup notice: {notice_path.name}')
        relative = Path('bundled-dependencies') / f'{name}-{version}' / notice_path.relative_to(source)
        entry['files'].append(write_markup_notice(relative, notice_path.read_bytes()))
        has_license |= notice_path.name.upper().startswith(('LICENSE', 'LICENCE', 'COPYING'))
    if name == selector_pin['name']:
        if (version != selector_pin['version']
                or package.get('checksum') != selector_pin['crateChecksum']
                or metadata.get('license') != selector_pin['declaredLicense']
                or metadata.get('repository') != selector_pin['repository']
                or metadata.get('authors') != selector_pin['authors']):
            raise SystemExit('Selectors package metadata changed; refresh MPL provenance.')
        vcs_path = source / '.cargo_vcs_info.json'
        if vcs_path.is_symlink() or vcs_path.stat().st_size > 16_384:
            raise SystemExit('Selectors VCS provenance is not a bounded regular file.')
        vcs = json.loads(vcs_path.read_text())
        if (vcs.get('git', {}).get('sha1') != selector_pin['upstreamRevision']
                or vcs.get('path_in_vcs') != selector_pin['pathInRepository']):
            raise SystemExit('Selectors cached VCS provenance differs from the reviewed revision.')
        source_header_path = source / selector_pin['sourceNoticeFile']
        if (source_header_path.is_symlink()
                or not source_header_path.resolve().is_relative_to(source.resolve())):
            raise SystemExit('Invalid selectors source-notice path.')
        with source_header_path.open('rb') as source_header_file:
            prefix = source_header_file.read(4096)
        if b'*/' not in prefix:
            raise SystemExit('Selectors source license header is missing.')
        header = prefix[:prefix.index(b'*/') + 2] + b'\n'
        if (header.decode('utf-8') != selector_pin['sourceNoticeHeader']
                or hashlib.sha256(header).hexdigest() != selector_pin['sourceNoticeSha256']):
            raise SystemExit('Selectors source license header differs from reviewed provenance.')
        base = Path('bundled-dependencies') / f'{name}-{version}'
        if not has_license:
            entry['files'].append(write_markup_notice(base / 'LICENSE-MPL-2.0.txt', canonical_mpl))
            has_license = True
        notice = (f"{name} {version} — {', '.join(selector_pin['authors'])}\n\n"
                  f"{selector_pin['sourceNoticeHeader']}\n"
                  f"Unmodified source: {selector_pin['repository']}/tree/"
                  f"{selector_pin['upstreamRevision']}/{selector_pin['pathInRepository']}\n"
                  f"Registry crate SHA-256: {selector_pin['crateChecksum']}\n\n"
                  f"{license_pin['provenance']}\n").encode('utf-8')
        entry['files'].append(write_markup_notice(base / 'SOURCE-NOTICE.txt', notice))
        entry['licenseTextProvenance'] = license_pin
        entry['upstreamRevision'] = selector_pin['upstreamRevision']
        entry['pathInRepository'] = selector_pin['pathInRepository']
    if not has_license:
        raise SystemExit(f'Cached markup dependency has no supplied or reviewed license text: {name}-{version}')
    markup_manifest['packages'].append(entry)

markup_manifest['totalNoticeBytes'] = markup_bytes
markup_manifest['noticeFileCount'] = markup_files
manifest_data = (json.dumps(markup_manifest, indent=2) + '\n').encode('utf-8')
write_generated_markup_manifest(manifest_data)
write_markup_notice(Path('markup-license-provenance.json'), markup_provenance_path.read_bytes())


# YAML and SQL use the exact production lockfile closure, not a guessed list of
# prototype dependencies. In particular yaml-rust2 names its notices MIT-LICENSE
# and Apache-LICENSE, and sqlparser supplies a separate Apache NOTICE.TXT.
# This collector is file-only and fails closed if a cached notice is missing.
structured_roots = ['yaml-rust2', 'sqlparser']
structured_pending = [locked_package(name) for name in structured_roots]
structured_closure = {}
while structured_pending:
    package = structured_pending.pop()
    key = (package['name'], package['version'])
    if key in structured_closure:
        continue
    if len(structured_closure) >= 128:
        raise SystemExit('Structured formatter notice closure exceeds 128 packages.')
    structured_closure[key] = package
    structured_pending.extend(locked_package(d) for d in package.get('dependencies', []))

structured_manifest = {
    'scope': 'Locked yaml-rust2 and sqlparser dependency closure; includes any locked optional or platform branches.',
    'cargoLockSha256': hashlib.sha256((suite / 'Cargo.lock').read_bytes()).hexdigest(),
    'roots': structured_roots,
    'packages': [],
}
structured_bytes = 0
structured_files = 0
for (name, version), package in sorted(structured_closure.items()):
    sources = sorted(registry.glob(f'*/{name}-{version}'))
    if len(sources) != 1:
        raise SystemExit(f'Missing or ambiguous cached structured license source: {name}-{version}')
    source = sources[0]
    manifest_file = source / 'Cargo.toml'
    if manifest_file.is_symlink() or manifest_file.stat().st_size > 2_000_000:
        raise SystemExit(f'Invalid cached structured manifest: {name}-{version}')
    metadata = tomllib.loads(manifest_file.read_text())['package']
    if metadata['name'] != name or metadata['version'] != version:
        raise SystemExit(f'Structured cache metadata does not match lockfile: {name}-{version}')
    candidates = {p for p in source.iterdir() if p.is_file() and any(
        term in p.name.upper() for term in ('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', 'COPYRIGHT', 'AUTHORS'))}
    if relative := metadata.get('license-file'):
        notice_path = source / relative
        if not notice_path.resolve().is_relative_to(source.resolve()) or not notice_path.is_file():
            raise SystemExit(f'Invalid structured license-file metadata: {name}-{version}')
        candidates.add(notice_path)
    entry = {
        'name': name, 'version': version, 'source': package.get('source'),
        'crateChecksum': package.get('checksum'), 'declaredLicense': metadata.get('license'),
        'cargoManifestSha256': hashlib.sha256(manifest_file.read_bytes()).hexdigest(),
        'files': [],
    }
    has_license = False
    for notice_path in sorted(candidates):
        if (notice_path.is_symlink()
                or not notice_path.resolve().is_relative_to(source.resolve())
                or notice_path.stat().st_size > 2_000_000):
            raise SystemExit(f'Unsafe or oversized cached structured notice: {notice_path.name}')
        data = notice_path.read_bytes()
        data.decode('utf-8')
        if structured_bytes + len(data) > 8_000_000 or structured_files >= 512:
            raise SystemExit('Structured notices exceed reviewed byte or file-count bounds.')
        relative = Path('bundled-dependencies') / f'{name}-{version}' / notice_path.relative_to(source)
        target = out / relative
        if (target.is_symlink()
                or not target.resolve().is_relative_to(out.resolve())
                or (target.exists() and target.read_bytes() != data)):
            raise SystemExit(f'Conflicting or unsafe bundled structured notice: {relative}')
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        structured_bytes += len(data)
        structured_files += 1
        entry['files'].append({'path': relative.as_posix(), 'bytes': len(data),
                               'sha256': hashlib.sha256(data).hexdigest()})
        has_license |= any(term in notice_path.name.upper() for term in ('LICENSE', 'LICENCE', 'COPYING'))
    if not has_license:
        raise SystemExit(f'Cached structured dependency has no supplied license text: {name}-{version}')
    if name == 'sqlparser' and not any(Path(f['path']).name == 'NOTICE.TXT' for f in entry['files']):
        raise SystemExit('sqlparser Apache NOTICE.TXT is missing; collection is incomplete.')
    structured_manifest['packages'].append(entry)

structured_manifest['totalNoticeBytes'] = structured_bytes
structured_manifest['noticeFileCount'] = structured_files
structured_manifest_path = out / 'structured-formatter-dependencies.json'
if (structured_manifest_path.is_symlink()
        or not structured_manifest_path.resolve().is_relative_to(out.resolve())):
    raise SystemExit('Invalid structured notice manifest destination.')
structured_manifest_path.write_text(json.dumps(structured_manifest, indent=2) + '\n')

# File workspaces use an isolated ZIP fork. This full-version closure deliberately
# does not replace or conflate the registry ZIP libraries used by other engines.
def collect_file_workspace_notices(suite, out, lock, registry):
    import stat, uuid

    def resolve(reference):
        parts = reference.split()
        matches = [p for p in lock['package'] if p['name'] == parts[0]
                   and (len(parts) == 1 or p['version'] == parts[1])]
        if len(matches) != 1:
            raise SystemExit(f'Ambiguous or missing file-workspace dependency: {reference}')
        return matches[0]

    roots = ['polymath-file-tools 0.1.0', 'rustix 1.1.6', 'zeroize 1.9.1', 'getrandom 0.4.3']
    pending = [resolve(r) for r in roots]
    closure = {}
    while pending:
        package = pending.pop()
        key = (package['name'], package['version'])
        if key in closure:
            continue
        if len(closure) >= 128:
            raise SystemExit('File-workspace notice closure exceeds 128 packages.')
        closure[key] = package
        pending.extend(resolve(d) for d in package.get('dependencies', []))
    fork_key = ('zip', '3.0.0-polymath.1')
    if fork_key not in closure or closure[fork_key].get('source'):
        raise SystemExit('File workspaces must select the isolated local ZIP fork.')

    local = {('polymath-file-tools', '0.1.0'): suite / 'crates/local-file-tools',
             fork_key: suite / 'vendor/zip-bounded'}
    totals = {'bytes': 0, 'files': 0}

    def read(source, path, limit=2_000_000):
        if (path.is_symlink() or not path.resolve().is_relative_to(source.resolve())
                or not path.is_file() or path.stat().st_size > limit):
            raise SystemExit(f'Unsafe or oversized file-workspace notice source: {path}')
        data = path.read_bytes()
        data.decode('utf-8')
        return data

    def write(relative, data, replace=False):
        if (relative.is_absolute() or '..' in relative.parts or len(data) > 2_000_000
                or totals['bytes'] + len(data) > 8_000_000 or totals['files'] >= 512):
            raise SystemExit('File-workspace notices exceed reviewed path/count/byte bounds.')
        data.decode('utf-8')
        # Anchor to destination directory and refuse symlink components. Immutable
        # texts must match an existing copy; only the derived manifest is refreshed.
        fd = os.open(out, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
        temporary = f'.file-notice-{uuid.uuid4().hex}.tmp'
        created = False
        try:
            for component in relative.parts[:-1]:
                try:
                    os.mkdir(component, 0o755, dir_fd=fd)
                except FileExistsError:
                    pass
                child = os.open(component, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=fd)
                os.close(fd)
                fd = child
            name = relative.name
            try:
                existing = os.stat(name, dir_fd=fd, follow_symlinks=False)
            except FileNotFoundError:
                existing = None
            if existing is not None:
                if not stat.S_ISREG(existing.st_mode) or existing.st_size > 2_000_000:
                    raise SystemExit('File-workspace notice destination must be a bounded regular file.')
                if not replace:
                    old_fd = os.open(name, os.O_RDONLY | os.O_NOFOLLOW, dir_fd=fd)
                    with os.fdopen(old_fd, 'rb') as stream:
                        old = stream.read(2_000_001)
                    if old != data:
                        raise SystemExit(f'Conflicting existing file-workspace notice: {relative}')
            descriptor = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW,
                                 0o644, dir_fd=fd)
            created = True
            with os.fdopen(descriptor, 'wb') as stream:
                stream.write(data)
                stream.flush()
            os.replace(temporary, name, src_dir_fd=fd, dst_dir_fd=fd)
            created = False
        finally:
            if created:
                os.unlink(temporary, dir_fd=fd)
            os.close(fd)
        totals['bytes'] += len(data)
        totals['files'] += 1
        return {'path': relative.as_posix(), 'bytes': len(data),
                'sha256': hashlib.sha256(data).hexdigest()}

    fork = local[fork_key]
    provenance = json.loads(read(fork, fork / 'PROVENANCE.json', 65_536))
    if (provenance['version'] != '3.0.0' or provenance['localVersion'] != fork_key[1]
            or provenance['license'] != 'MIT'
            or provenance['registryChecksum'] != '12598812502ed0105f607f941c386f43d441e00148fce9dec3ca5ffb0bde9308'):
        raise SystemExit('Bounded ZIP provenance identity differs from the reviewed fork.')
    vcs = json.loads(read(fork, fork / '.cargo_vcs_info.json', 16_384))
    if vcs != provenance['vcs'] or vcs['git']['sha1'] != '8c01cb7fec6c4f696f8306f1942044dcf1a8f5b2':
        raise SystemExit('Bounded ZIP upstream revision provenance changed.')
    for filename, digest in [('LICENSE', provenance['licenseSha256']),
                             ('POLYMATH.patch', provenance['patchSha256'])]:
        if hashlib.sha256(read(fork, fork / filename)).hexdigest() != digest:
            raise SystemExit(f'Bounded ZIP pinned content changed: {filename}')
    expected_changes = {'Cargo.toml', 'src/read/config.rs', 'src/read.rs', 'src/read/stream.rs', 'src/spec.rs'}
    if (len(provenance['changedFiles']) != len(expected_changes)
            or {p['path'] for p in provenance['changedFiles']} != expected_changes):
        raise SystemExit('Bounded ZIP changed-file provenance set differs from the reviewed fork.')
    upstream_manifest = read(fork, fork / 'Cargo.toml.upstream')
    upstream_pin = next(p for p in provenance['changedFiles'] if p['path'] == 'Cargo.toml')
    original_metadata = tomllib.loads(read(fork, fork / 'Cargo.toml.orig').decode())['package']
    if (hashlib.sha256(upstream_manifest).hexdigest() != upstream_pin['upstreamSha256']
            or original_metadata['name'] != 'zip' or original_metadata['version'] != '3.0.0'):
        raise SystemExit('Bounded ZIP original manifest provenance changed.')
    for changed in provenance['changedFiles']:
        path = Path(changed['path'])
        if path.is_absolute() or '..' in path.parts:
            raise SystemExit('Unsafe bounded ZIP source provenance path.')
        if hashlib.sha256(read(fork, fork / path)).hexdigest() != changed['patchedSha256']:
            raise SystemExit(f'Bounded ZIP patched source differs from provenance: {path}')

    manifest = {
        'scope': 'Mac file workspaces: locked core, isolated ZIP fork, crypto, rustix, zeroize and entropy closure; optional/platform branches included conservatively.',
        'cargoLockSha256': hashlib.sha256((suite / 'Cargo.lock').read_bytes()).hexdigest(),
        'roots': roots, 'packages': [], 'missingLicenseTexts': [],
        'localFork': {'name': fork_key[0], 'version': fork_key[1],
                      'upstreamVersion': provenance['version'],
                      'upstreamRegistryChecksum': provenance['registryChecksum'],
                      'upstreamRevision': vcs['git']['sha1'],
                      'note': 'Local path fork, not a registry package checksum or global replacement.'},
    }
    for (name, version), package in sorted(closure.items()):
        if package.get('source'):
            sources = sorted(registry.glob(f'*/{name}-{version}'))
            if len(sources) != 1:
                raise SystemExit(f'Missing or ambiguous cached file-workspace license: {name}-{version}')
            source = sources[0]
            source_kind = 'locked registry cache'
        else:
            source = local.get((name, version))
            if source is None:
                raise SystemExit(f'Unreviewed local file-workspace dependency: {name}-{version}')
            source_kind = 'local authored crate' if (name, version) != fork_key else 'local upstream fork'
        cargo_bytes = read(source, source / 'Cargo.toml')
        metadata = tomllib.loads(cargo_bytes.decode())['package']
        if metadata['name'] != name or metadata['version'] != version:
            raise SystemExit(f'File-workspace cached package identity mismatch: {name}-{version}')
        candidates = {p for p in source.iterdir() if p.is_file() and any(
            term in p.name.upper() for term in ('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', 'COPYRIGHT', 'AUTHORS'))}
        if relative := metadata.get('license-file'):
            candidates.add(source / relative)
        if (name, version) == fork_key:
            candidates.update(source / f for f in ('PROVENANCE.json', 'PATCHES.md', 'POLYMATH.patch',
                                                   'Cargo.toml.orig', 'Cargo.toml.upstream', '.cargo_vcs_info.json'))
        entry = {'name': name, 'version': version, 'sourceKind': source_kind,
                 'source': package.get('source'), 'crateChecksum': package.get('checksum'),
                 'declaredLicense': metadata.get('license'),
                 'cargoManifestSha256': hashlib.sha256(cargo_bytes).hexdigest(), 'files': []}
        has_license = False
        for notice in sorted(candidates):
            data = read(source, notice)
            relative = Path('bundled-dependencies') / f'{name}-{version}' / notice.relative_to(source)
            entry['files'].append(write(relative, data))
            has_license |= any(term in notice.name.upper() for term in ('LICENSE', 'LICENCE', 'COPYING'))
        if not has_license:
            # r-efi is only getrandom's UEFI branch, not part of the Mac binary.
            # Its published crate omits the license texts; AUTHORS is not a license.
            non_mac = name == 'r-efi' and version == '6.0.0'
            manifest['missingLicenseTexts'].append({
                'name': name, 'version': version, 'macPackagingBlocker': not non_mac,
                'reason': 'Cached published crate omits license text; no download or substitute was used.',
                'platform': 'UEFI-only branch' if non_mac else 'requires review'})
        manifest['packages'].append(entry)
    manifest['totalNoticeBytes'] = totals['bytes']
    manifest['noticeFileCount'] = totals['files']
    write(Path('file-workspace-dependencies.json'), (json.dumps(manifest, indent=2) + '\n').encode(), replace=True)
    if any(p['macPackagingBlocker'] for p in manifest['missingLicenseTexts']):
        raise SystemExit('File-workspace license closure is incomplete; see its generated manifest.')
    return manifest

collect_file_workspace_notices(suite, out, lock, registry)


# Native HTTP workspaces select their own reqwest fork. This conservative locked
# closure includes optional and other-platform branches; it does not alter other
# consumers or fetch missing notices. Exact local provenance is kept separate.
def collect_request_workspace_notices(suite, out, lock, registry):
    import stat, uuid

    def resolve(reference):
        parts = reference.split()
        found = [p for p in lock['package'] if p['name'] == parts[0]
                 and (len(parts) == 1 or p['version'] == parts[1])]
        if len(found) != 1:
            raise SystemExit(f'Ambiguous request-workspace dependency: {reference}')
        return found[0]

    roots = ['polymath-request-tools 0.1.0', 'polymath-request-host 0.0.0']
    pending = [resolve(r) for r in roots]
    closure = {}
    while pending:
        package = pending.pop()
        key = (package['name'], package['version'])
        if key in closure:
            continue
        if len(closure) >= 384:
            raise SystemExit('Request-workspace notice closure exceeds384 packages.')
        closure[key] = package
        pending.extend(resolve(d) for d in package.get('dependencies', []))
    fork_key = ('reqwest', '0.13.5-polymath.1')
    if fork_key not in closure or closure[fork_key].get('source'):
        raise SystemExit('Request workspaces must select the isolated local reqwest fork.')
    local = {('polymath-request-tools', '0.1.0'): suite / 'crates/request-tools',
             ('polymath-request-host', '0.0.0'): suite / 'crates/request-host',
             fork_key: suite / 'vendor/reqwest-explicit'}
    totals = {'bytes': 0, 'files': 0}
    def read(source, path, limit=2_000_000):
        if (path.is_symlink() or not path.resolve().is_relative_to(source.resolve())
                or not path.is_file() or path.stat().st_size > limit):
            raise SystemExit(f'Unsafe or oversized request-workspace notice source: {path}')
        data = path.read_bytes()
        data.decode('utf-8')
        return data

    def write(relative, data, replace=False):
        if (relative.is_absolute() or '..' in relative.parts or len(data) > 2_000_000
                or totals['bytes'] + len(data) > 16_000_000 or totals['files'] >= 1024):
            raise SystemExit('Request-workspace notices exceed reviewed path/count/byte bounds.')
        data.decode('utf-8')
        # Anchor to destination directory and refuse symlink components. Immutable
        # texts must match an existing copy; only the derived manifest is refreshed.
        fd = os.open(out, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
        temporary = f'.request-notice-{uuid.uuid4().hex}.tmp'
        created = False
        try:
            for component in relative.parts[:-1]:
                try:
                    os.mkdir(component, 0o755, dir_fd=fd)
                except FileExistsError:
                    pass
                child = os.open(component, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=fd)
                os.close(fd)
                fd = child
            name = relative.name
            try:
                existing = os.stat(name, dir_fd=fd, follow_symlinks=False)
            except FileNotFoundError:
                existing = None
            if existing is not None:
                if not stat.S_ISREG(existing.st_mode) or existing.st_size > 2_000_000:
                    raise SystemExit('Request-workspace notice destination must be a bounded regular file.')
                if not replace:
                    old_fd = os.open(name, os.O_RDONLY | os.O_NOFOLLOW, dir_fd=fd)
                    with os.fdopen(old_fd, 'rb') as stream:
                        old = stream.read(2_000_001)
                    if old != data:
                        raise SystemExit(f'Conflicting existing request-workspace notice: {relative}')
            descriptor = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW,
                                 0o644, dir_fd=fd)
            created = True
            with os.fdopen(descriptor, 'wb') as stream:
                stream.write(data)
                stream.flush()
            os.replace(temporary, name, src_dir_fd=fd, dst_dir_fd=fd)
            created = False
        finally:
            if created:
                os.unlink(temporary, dir_fd=fd)
            os.close(fd)
        totals['bytes'] += len(data)
        totals['files'] += 1
        return {'path': relative.as_posix(), 'bytes': len(data),
                'sha256': hashlib.sha256(data).hexdigest()}

    fork = local[fork_key]
    provenance = json.loads(read(fork, fork / 'PROVENANCE.json', 65_536))
    if (provenance['package'] != 'reqwest' or provenance['upstreamVersion'] != '0.13.5'
            or provenance['localVersion'] != fork_key[1]
            or provenance['license'] != 'MIT OR Apache-2.0'
            or provenance['registryChecksum'] != '16a1cfa75cc186dd73d5818e510e042e40927bccc9c236b061cea97e1eb08029'
            or provenance.get('globalPatch') is not False):
        raise SystemExit('Explicit-header reqwest provenance identity changed.')
    vcs = json.loads(read(fork, fork / '.cargo_vcs_info.json', 16_384))
    if (vcs['git']['sha1'] != provenance['upstreamVcsCommit']
            or vcs['git']['sha1'] != 'de55373434f07f42926599dbb5a88550d8e55112'):
        raise SystemExit('Explicit-header reqwest upstream revision changed.')
    if ({p['path'] for p in provenance['changedFiles']} != {'Cargo.toml', 'src/async_impl/client.rs'}
            or len(provenance['changedFiles']) != 2):
        raise SystemExit('Explicit-header reqwest change set differs from reviewed patch.')
    for entry in provenance['changedFiles']:
        if hashlib.sha256(read(fork, fork / entry['path'])).hexdigest() != entry['patchedSha256']:
            raise SystemExit('Explicit-header reqwest patched source hash changed.')
    pin = next(p for p in provenance['changedFiles'] if p['path'] == 'Cargo.toml')
    if hashlib.sha256(read(fork, fork / 'Cargo.toml.upstream')).hexdigest() != pin['upstreamSha256']:
        raise SystemExit('Explicit-header reqwest upstream manifest changed.')
    original = tomllib.loads(read(fork, fork / 'Cargo.toml.orig').decode())['package']
    if original['name'] != 'reqwest' or original['version'] != '0.13.5':
        raise SystemExit('Explicit-header reqwest original package identity changed.')
    for entry in provenance['licenses']:
        if entry['path'] not in ('LICENSE-MIT', 'LICENSE-APACHE'):
            raise SystemExit('Unexpected reqwest license provenance path.')
        if hashlib.sha256(read(fork, fork / entry['path'])).hexdigest() != entry['sha256']:
            raise SystemExit('Explicit-header reqwest license hash changed.')
    if hashlib.sha256(read(fork, fork / 'POLYMATH.patch')).hexdigest() != provenance['patchSha256']:
        raise SystemExit('Explicit-header reqwest patch hash changed.')
    inactive = {
        ('jni', '0.22.4'): 'Android/doc-only optional verifier branch',
        ('jni-macros', '0.22.4'): 'Android JNI branch',
        ('jni-sys-macros', '0.4.1'): 'Android JNI branch',
        ('rustls-platform-verifier-android', '0.2.0'): 'Android-only verifier branch',
        ('r-efi', '6.0.0'): 'UEFI-only entropy branch',
        ('valuable', '0.1.1'): 'Optional tracing_unstable branch; not enabled in Mac packaging',
    }
    flags = os.environ.get('RUSTFLAGS', '') + os.environ.get('CARGO_ENCODED_RUSTFLAGS', '')
    if 'tracing_unstable' in flags:
        raise SystemExit('tracing_unstable enables an uncollected valuable license; review before packaging.')
    manifest = {
        'scope': 'Locked native request core/host and isolated reqwest closure; optional and platform branches included conservatively, not an active-feature SBOM.',
        'cargoLockSha256': hashlib.sha256((suite / 'Cargo.lock').read_bytes()).hexdigest(),
        'roots': roots, 'packages': [], 'missingLicenseTexts': [],
        'localFork': {'name': fork_key[0], 'version': fork_key[1],
                      'upstreamVersion': provenance['upstreamVersion'],
                      'upstreamRegistryChecksum': provenance['registryChecksum'],
                      'upstreamRevision': provenance['upstreamVcsCommit'],
                      'note': 'Local path fork; upstream checksum is provenance, not checksum of local modified content.'},
    }
    for (name, version), package in sorted(closure.items()):
        if package.get('source'):
            sources = sorted(registry.glob(f'*/{name}-{version}'))
            if len(sources) != 1:
                raise SystemExit(f'Missing/ambiguous cached request notice source: {name}-{version}')
            source = sources[0]
            source_kind = 'locked registry cache'
        else:
            source = local.get((name, version))
            if source is None:
                raise SystemExit(f'Unreviewed local request dependency: {name}-{version}')
            source_kind = 'local upstream fork' if (name, version) == fork_key else 'local authored crate'
        cargo_bytes = read(source, source / 'Cargo.toml')
        metadata = tomllib.loads(cargo_bytes.decode())['package']
        if metadata['name'] != name or metadata['version'] != version:
            raise SystemExit(f'Request notice package identity mismatch: {name}-{version}')
        # Include nested bundled crypto notices, including AWS-LC and ring's
        # third-party code. Do not stop at a root license that points elsewhere.
        candidates = {p for p in source.rglob('*') if p.is_file() and p.name.upper().startswith(
            ('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', 'COPYRIGHT', 'AUTHORS'))}
        if relative := metadata.get('license-file'):
            candidates.add(source / relative)
        if (name, version) == fork_key:
            candidates.update(source / f for f in ('PROVENANCE.json', 'PATCHES.md', 'POLYMATH.patch',
                                                   'Cargo.toml.orig', 'Cargo.toml.upstream', '.cargo_vcs_info.json'))
        if len(candidates) > 512:
            raise SystemExit(f'Too many request notices for {name}-{version}.')
        entry = {'name': name, 'version': version, 'sourceKind': source_kind,
                 'source': package.get('source'), 'crateChecksum': package.get('checksum'),
                 'declaredLicense': metadata.get('license'),
                 'cargoManifestSha256': hashlib.sha256(cargo_bytes).hexdigest(), 'files': []}
        has_license = False
        for notice in sorted(candidates):
            data = read(source, notice)
            relative = Path('bundled-dependencies') / f'{name}-{version}' / notice.relative_to(source)
            entry['files'].append(write(relative, data))
            has_license |= notice.name.upper().startswith(('LICENSE', 'LICENCE', 'COPYING'))
        if not has_license:
            excluded = inactive.get((name, version))
            manifest['missingLicenseTexts'].append({
                'name': name, 'version': version, 'macPackagingBlocker': excluded is None,
                'reason': 'Published cached crate has no supplied license text; no substitute or download used.',
                'excludedBranch': excluded})
        manifest['packages'].append(entry)
    manifest['totalNoticeBytes'] = totals['bytes']
    manifest['noticeFileCount'] = totals['files']
    write(Path('request-workspace-dependencies.json'), (json.dumps(manifest, indent=2) + '\n').encode(), replace=True)
    if any(p['macPackagingBlocker'] for p in manifest['missingLicenseTexts']):
        raise SystemExit('Request-workspace license closure is incomplete; inspect its manifest.')
    return manifest

collect_request_workspace_notices(suite, out, lock, registry)
