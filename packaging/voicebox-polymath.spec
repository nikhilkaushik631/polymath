# Polymath Apple Silicon voice runtime. Keep exposed engines and their auxiliary
# data; exclude unused engines and standalone integration/demo tools.
import os
import importlib.metadata
import sys
from pathlib import Path

packaging = Path(SPECPATH)
sys.path.insert(0, str(packaging))
from voicebox_packaging_profile import EXCLUDED_MODULES, keep_data, keep_module

source = Path(os.environ['POLYMATH_VOICEBOX_SOURCE']).resolve()
backend = source / 'backend'

from PyInstaller.utils.hooks import collect_submodules
from PyInstaller.utils.hooks import collect_all as upstream_collect_all


def collect_all(package):
    data, binaries, modules = upstream_collect_all(package, filter_submodules=keep_module)
    return ([(src, dest) for src, dest in data
             if keep_data(str(Path(dest) / Path(src).name))], binaries,
            [name for name in modules if keep_module(name)])

from PyInstaller.utils.hooks import copy_metadata

datas = []
binaries = []
hiddenimports = ['backend', 'backend.main', 'backend.config', 'backend.database', 'backend.models', 'backend.services.profiles', 'backend.services.history', 'backend.services.tts', 'backend.services.transcribe', 'backend.utils.platform_detect', 'backend.backends', 'backend.backends.pytorch_backend', 'backend.backends.qwen_custom_voice_backend', 'backend.backends.qwen_voice_design_backend', 'backend.utils.audio', 'backend.utils.cache', 'backend.utils.progress', 'backend.utils.hf_progress', 'backend.services.cuda', 'backend.services.effects', 'backend.utils.effects', 'backend.services.versions', 'pedalboard', 'chatterbox', 'chatterbox.tts_turbo', 'chatterbox.mtl_tts', 'backend.backends.chatterbox_backend', 'backend.backends.chatterbox_turbo_backend', 'backend.backends.luxtts_backend', 'zipvoice', 'zipvoice.luxvoice', 'torch', 'transformers', 'fastapi', 'uvicorn', 'sqlalchemy', 'soundfile', 'qwen_tts', 'qwen_tts.inference', 'qwen_tts.inference.qwen3_tts_model', 'qwen_tts.inference.qwen3_tts_tokenizer', 'qwen_tts.core', 'qwen_tts.cli', 'requests', 'pkg_resources.extern', 'backend.backends.hume_backend', 'tada', 'tada.modules', 'tada.modules.tada', 'tada.modules.encoder', 'tada.modules.decoder', 'tada.modules.aligner', 'tada.modules.acoustic_spkr_verf', 'tada.nn', 'tada.nn.vibevoice', 'tada.utils', 'tada.utils.gray_code', 'tada.utils.text', 'backend.utils.dac_shim', 'torchaudio', 'backend.backends.kokoro_backend', 'en_core_web_sm', 'loguru', 'backend.mcp_server', 'backend.mcp_server.server', 'backend.mcp_server.tools', 'backend.mcp_server.context', 'backend.mcp_server.resolve', 'backend.mcp_server.events', 'sse_starlette', 'backend.backends.mlx_backend', 'mlx', 'mlx.core', 'mlx.nn', 'mlx_audio', 'mlx_audio.tts', 'mlx_audio.stt', 'mlx_lm', 'backend.backends.qwen_llm_backend', 'backend.backends.chatterbox_mlx_backend', 'backend.backends.omnivoice_backend', 'backend.utils.transformers5_compat', 'omnivoice', 'omnivoice.models.omnivoice', 'omnivoice.utils.audio', 'omnivoice.utils.text', 'omnivoice.utils.voice_design', 'omnivoice.utils.duration', 'omnivoice.utils.lang_map', 'pydub']
datas += copy_metadata('qwen-tts')
datas += copy_metadata('requests')
datas += copy_metadata('transformers')
datas += copy_metadata('huggingface-hub')
datas += copy_metadata('tokenizers')
datas += copy_metadata('safetensors')
datas += copy_metadata('tqdm')
datas += copy_metadata('omnivoice')
hiddenimports += collect_submodules('jaraco')
hiddenimports += collect_submodules('backend.vendor')
hiddenimports += collect_submodules('transformers.models.dac')
hiddenimports += collect_submodules('transformers.models.hubert')
hiddenimports += collect_submodules('mlx')
hiddenimports += collect_submodules('mlx_audio', filter=keep_module)
hiddenimports += collect_submodules('mlx_lm')
# Some model package imports attempt HF metadata resolution even offline.
# Enumerate retained source modules from wheel metadata without importing them.
for entry in importlib.metadata.distribution('mlx-audio').files or []:
    path = str(entry).replace('\\', '/')
    if path.endswith('.py') and path.startswith((
            'mlx_audio/tts/models/qwen3/', 'mlx_audio/tts/models/qwen3_tts/',
            'mlx_audio/tts/models/chatterbox/')):
        module = path[:-3].replace('/', '.')
        if module.endswith('.__init__'):
            module = module[:-9]
        if keep_module(module):
            hiddenimports.append(module)
tmp_ret = collect_all('spacy_pkuseg')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('zipvoice')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('linacodec')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('lazy_loader')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('librosa')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('qwen_tts')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('inflect')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('piper_phonemize')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('language_tags')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('espeakng_loader')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('pykakasi')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('mlx')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('mlx_audio')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]
tmp_ret = collect_all('mlx_lm')
datas += tmp_ret[0]; binaries += tmp_ret[1]; hiddenimports += tmp_ret[2]


a = Analysis(
    [str(packaging / 'voicebox-runtime-entry.py')],
    pathex=[str(source), str(backend)],
    binaries=binaries,
    datas=datas,
    hiddenimports=sorted({name for name in hiddenimports if keep_module(name)} | {'backend.server'}),
    hookspath=[str(backend / 'pyi_hooks')],
    hooksconfig={},
    runtime_hooks=[str(backend / name) for name in ['pyi_rth_numpy_compat.py', 'pyi_rth_torch_compiler_disable.py']],
    excludes=list(EXCLUDED_MODULES),
    noarchive=False,
    optimize=0,
)
# Hooks can collect package tests or standalone protoc executables after the
# initial data filtering. Apply the same explicit policy to final TOC entries.
a.datas = [entry for entry in a.datas if keep_data(entry[0])]
a.binaries = [entry for entry in a.binaries if keep_data(entry[0])]
pyz = PYZ(a.pure)

exe = EXE(
    pyz,
    a.scripts,
    a.binaries,
    a.datas,
    [],
    name='voicebox-server',
    debug=False,
    bootloader_ignore_signals=False,
    strip=False,
    upx=True,
    upx_exclude=[],
    runtime_tmpdir=None,
    console=True,
    disable_windowed_traceback=False,
    argv_emulation=False,
    target_arch=None,
    codesign_identity=None,
    entitlements_file=None,
)
