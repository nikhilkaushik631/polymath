"""Polymath's TTS-only host profile, retaining the upstream server/watchdog CLI."""
import os
import runpy
import sys

# Fixed at packaging time: ordinary voice use cannot enable a second agent server
# or upstream cloud/LLM/capture integrations through inherited environment values.
os.environ['VOICEBOX_RUNTIME_PROFILE'] = 'polymath'
os.environ['VOICEBOX_MCP_ENABLED'] = '0'
os.environ['VOICEBOX_CLOUD_ENABLED'] = '0'

def check_frozen_imports():
    """Exercise lazy engine imports only; never construct or load a voice model."""
    import importlib
    import importlib.util
    import json
    from pathlib import Path
    import tempfile

    # Even a direct CLI invocation must not consult the user's voice/model caches.
    with tempfile.TemporaryDirectory(prefix='polymath-voice-imports-') as directory:
        root = Path(directory)
        cache = root / 'models'
        os.environ.update(
            HOME=str(root), XDG_CACHE_HOME=str(root / 'cache'),
            XDG_CONFIG_HOME=str(root / 'config'), XDG_DATA_HOME=str(root / 'data'),
            VOICEBOX_DATA_DIR=str(root / 'voicebox'), VOICEBOX_MODELS_DIR=str(cache / 'hub'),
            HF_HOME=str(cache), HF_HUB_CACHE=str(cache / 'hub'),
            HUGGINGFACE_HUB_CACHE=str(cache / 'hub'), HF_DATASETS_CACHE=str(cache / 'datasets'),
            TRANSFORMERS_CACHE=str(cache / 'transformers'), TORCH_HOME=str(cache / 'torch'),
            HF_HUB_OFFLINE='1', TRANSFORMERS_OFFLINE='1', HF_HUB_DISABLE_TELEMETRY='1',
            NUMBA_CACHE_DIR=str(root / 'numba'), PYTHONDONTWRITEBYTECODE='1',
        )
        imported = []
        # Install the same compatibility patches that engine loading uses.
        importlib.import_module('backend.backends')
        importlib.import_module('backend.utils.transformers5_compat').install()
        for name in (
            'mlx_audio.tts.models.qwen3_tts',
            'mlx_audio.tts.models.chatterbox.chatterbox',
            'qwen_tts.inference.qwen3_tts_model', 'zipvoice.luxvoice',
            'linacodec', 'omnivoice', 'onnxruntime', 'piper_phonemize',
            'jieba', 'pykakasi', 'spacy_pkuseg', 'librosa', 'numba',
            'pedalboard', 'pydub',
        ):
            importlib.import_module(name)
            imported.append(name)
        omitted = ['fastmcp', 'mcp', 'gradio', 'chatterbox', 'tada', 'kokoro', 'misaki', 'perth']
        present = [name for name in omitted if importlib.util.find_spec(name) is not None]
        if present:
            raise RuntimeError(f'Excluded packages still bundled: {present}')
        files = [str(path.relative_to(cache)) for path in cache.rglob('*') if path.is_file()]
        if files:
            raise RuntimeError(f'Import check unexpectedly created model-cache files: {files}')
        print('POLYMATH_IMPORT_CHECK=' + json.dumps({
            'status': 'passed', 'imported': imported, 'omitted': omitted, 'model_files': files,
            'not_covered': 'Model loading, speech inference, likeness and latency.',
        }), flush=True)


if __name__ == '__main__':
    if sys.argv[1:] == ['--polymath-check-imports']:
        check_frozen_imports()
    else:
        runpy.run_module('backend.server', run_name='__main__')
