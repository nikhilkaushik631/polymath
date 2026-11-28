"""Polymath Apple Silicon runtime profile; retained engines and voice data stay intact.

Do not add broad model/converter exclusions: Lux imports ONNX and Whisper, and
MLX TTS imports mlx_lm.convert. This module is pure data for static validation.
"""
import re
import hashlib

OMITTED_DISTRIBUTIONS = frozenset({
    'fastmcp', 'fastmcp-slim', 'mcp', 'gradio', 'gradio-client', 'hf-gradio',
    # Unexposed engines with no stored profiles/history in the reviewed local inventory.
    'chatterbox-tts', 'hume-tada', 'kokoro', 'misaki', 'unidic-lite',
    'en-core-web-sm', 'resemble-perth',
})
RETAINED_ENGINES = frozenset({
    'qwen', 'qwen_custom_voice', 'qwen_voice_design', 'luxtts',
    'chatterbox', 'omnivoice',
})
REQUIRED_DISTRIBUTIONS = frozenset({
    'qwen-tts', 'zipvoice', 'linacodec', 'omnivoice', 'mlx', 'mlx-audio',
    'mlx-lm', 'torch', 'torchaudio', 'onnxruntime', 'librosa', 'numba',
    'llvmlite', 'soundfile', 'pedalboard', 'piper-phonemize', 'jieba',
    # MLX multilingual Chatterbox tokenization still needs these packages.
    'pykakasi', 'spacy-pkuseg',
})
EXCLUDED_MODULES = (
    'fastmcp', 'mcp', 'gradio', 'gradio_client', 'hf_gradio',
    'backend.mcp_server.server', 'backend.mcp_server.tools',
    'backend.mcp_server.context', 'backend.mcp_server.resolve',
    'backend.backends.qwen_llm_backend', 'backend.backends.openai_compat_backend',
    'backend.routes.transcription', 'backend.routes.llm', 'backend.routes.captures',
    'backend.routes.channels', 'backend.routes.settings', 'backend.routes.cuda',
    'backend.routes.rocm', 'backend.routes.speak', 'backend.routes.mcp_bindings',
    'backend.routes.cloud', 'backend.routes.openai_compat',
    'backend.services.cloud', 'backend.services.captures',
    'mlx_audio.stt', 'mlx_audio.vad', 'mlx_audio.lid',
    'mlx_audio.server', 'mlx_audio.web', 'mlx_audio.tts.generate',
    # Lux's onnx_modeling imports bin.infer_zipvoice.get_vocoder. Keep that
    # namespace and inference module; remove only standalone training/export tools.
    'zipvoice.bin.train_zipvoice', 'zipvoice.bin.train_zipvoice_distill',
    'zipvoice.bin.train_zipvoice_dialog', 'zipvoice.bin.train_zipvoice_dialog_stereo',
    'zipvoice.bin.prepare_dataset', 'zipvoice.bin.prepare_tokens',
    'zipvoice.bin.compute_fbank', 'zipvoice.bin.generate_averaged_model',
    'zipvoice.bin.onnx_export', 'zipvoice.bin.tensorrt_export', 'qwen_tts.cli',
    # __init__ imports scripts.convert.convert_from_source eagerly; keep that
    # module/namespace even though Polymath does not perform weight conversion.
    'mlx_audio.tts.models.chatterbox.scripts.convert_chatterbox',
    'mlx_audio.tts.models.chatterbox_turbo.scripts',
    # The retained Chatterbox implementation is MLX multilingual. Perth is
    # imported only by the excluded PyTorch implementation, not this MLX path.
    'chatterbox', 'tada', 'kokoro', 'misaki', 'unidic_lite', 'en_core_web_sm', 'perth',
    'backend.backends.chatterbox_backend', 'backend.backends.chatterbox_turbo_backend',
    'backend.backends.hume_backend', 'backend.backends.kokoro_backend',
    'mlx_audio.tts.models.chatterbox_turbo', 'mlx_audio.tts.models.kokoro',
    'nvidia',
)


def keep_module(name):
    return not any(name == prefix or name.startswith(prefix + '.')
                   for prefix in EXCLUDED_MODULES)


def keep_data(name):
    normalized = str(name).replace('\\', '/')
    parts = normalized.split('/')
    if any(part in {'test', 'tests', '__pycache__'} for part in parts):
        return False
    if normalized in {'torch/bin/protoc', 'torch/bin/protoc-3.21.12.0'}:
        return False
    return keep_module(normalized.removesuffix('.py').replace('/', '.'))


def install_profile(full_freeze):
    lines, removed, present = [], [], set()
    for line in full_freeze.splitlines():
        match = re.match(r'^([A-Za-z0-9_.-]+)(?:==| @ )', line)
        name = re.sub(r'[-_.]+', '-', match.group(1)).lower() if match else None
        if name in OMITTED_DISTRIBUTIONS:
            removed.append(name)
        else:
            lines.append(line)
            if name:
                present.add(name)
    missing = REQUIRED_DISTRIBUTIONS - present
    if missing:
        raise ValueError('Required voice dependencies missing from freeze: ' + ', '.join(sorted(missing)))
    return '\n'.join(lines) + '\n', sorted(removed)


def can_reuse_environment(python_version, actual_freeze, recorded_freeze, previous,
                          install_text, source_commit, input_lock_sha256):
    """Allow the small-disk path only for an exact, previously recorded install."""
    digest = lambda text: hashlib.sha256(text.encode()).hexdigest()
    return (
        python_version == '3.12'
        and isinstance(previous, dict)
        and previous.get('source_commit') == source_commit
        and previous.get('packaging_profile') == 'polymath-tts-selected-engines'
        and previous.get('input_lock_sha256') == input_lock_sha256
        and actual_freeze == recorded_freeze == install_text
        and previous.get('dependency_freeze_sha256') == digest(recorded_freeze)
        and previous.get('install_profile_sha256') == digest(install_text)
    )
