#!/usr/bin/env python3
"""Dependency-free source checks; does not substitute for frozen runtime tests."""
import ast
import hashlib
import importlib.util
import os
from pathlib import Path
import runpy
import sys
from types import ModuleType, SimpleNamespace
from typing import Optional
import threading
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT.parent / 'voicebox' / 'backend'
PROFILE = runpy.run_path(str(ROOT / 'packaging/voicebox_packaging_profile.py'))


def source_functions(relative, names, namespace):
    tree = ast.parse((SOURCE / relative).read_text())
    functions = [node for node in tree.body if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))
                 and node.name in names]
    if len(functions) != len(names):
        raise AssertionError('Source function inventory changed')
    exec(compile(ast.Module(body=functions, type_ignores=[]), str(relative), 'exec'), namespace)
    return namespace


class HostVoiceProfileTests(unittest.TestCase):
    def test_host_router_profile_imports_only_kept_domains(self):
        core = {'health', 'profiles', 'generations', 'history', 'stories', 'effects', 'audio', 'models', 'tasks', 'events'}
        extra = {'channels', 'transcription', 'llm', 'captures', 'settings', 'cuda', 'rocm', 'speak', 'mcp_bindings', 'cloud', 'openai_compat'}
        namespace = source_functions(Path('routes/__init__.py'), {'register_routers'},
                                     {'os': os, 'FastAPI': object, '__package__': 'backend.routes'})
        for embedded in [True, False]:
            selected = core if embedded else core | extra
            modules = {}
            for package in ['backend', 'backend.routes']:
                module = ModuleType(package)
                module.__path__ = []
                modules[package] = module
            for name in selected:
                module = ModuleType('backend.routes.' + name)
                module.router = name
                modules[module.__name__] = module
            included = []
            with patch.dict(sys.modules, modules), patch.dict(os.environ, {'VOICEBOX_RUNTIME_PROFILE': 'polymath' if embedded else ''}):
                namespace['register_routers'](SimpleNamespace(include_router=included.append))
            self.assertEqual(set(included), selected)
            self.assertEqual(len(included), len(selected))

    def test_host_model_listing_reports_retained_and_unavailable_tts_engines(self):
        functions = {
            '_get_qwen_model_configs', '_get_qwen_custom_voice_configs',
            '_get_qwen_voice_design_configs', '_get_non_qwen_tts_configs',
            '_get_whisper_configs', '_get_qwen_llm_configs', 'get_all_model_configs',
            'get_tts_model_configs', 'get_llm_model_configs', 'get_stt_model_configs',
            'engine_unavailable_reason',
        }
        namespace = source_functions(Path('backends/__init__.py'), functions, {
            'os': os, 'ModelConfig': SimpleNamespace, 'get_backend_type': lambda: 'mlx',
            'Optional': Optional, 'is_intel_mac': lambda: False,
            'CHATTERBOX_MLX_S3_TOKENIZER_REPO': 'not-downloaded',
        })
        for embedded in [True, False]:
            with patch.dict(os.environ, {'VOICEBOX_RUNTIME_PROFILE': 'polymath' if embedded else ''}):
                tts = {entry.engine for entry in namespace['get_tts_model_configs']()}
                self.assertEqual(tts, {'qwen', 'qwen_custom_voice', 'qwen_voice_design', 'luxtts',
                                       'chatterbox', 'chatterbox_turbo', 'tada', 'kokoro', 'omnivoice'})
                engines = {entry.engine for entry in namespace['get_all_model_configs']()}
                self.assertEqual(engines, tts if embedded else tts | {'whisper', 'qwen_llm'})
                available = {engine for engine in tts if namespace['engine_unavailable_reason'](engine) is None}
                self.assertEqual(available, PROFILE['RETAINED_ENGINES'] if embedded else tts)
                self.assertEqual(bool(namespace['get_stt_model_configs']()), not embedded)
                self.assertEqual(bool(namespace['get_llm_model_configs']()), not embedded)

    def test_required_runtime_imports_and_voice_assets_are_not_excluded(self):
        for name in ['zipvoice.luxvoice', 'zipvoice.onnx_modeling',
                     'zipvoice.bin', 'zipvoice.bin.infer_zipvoice', 'mlx_lm.convert',
                     'mlx_audio.tts.models.qwen3', 'onnxruntime', 'pykakasi', 'spacy_pkuseg',
                     'mlx_audio.tts.models.chatterbox',
                     'mlx_audio.tts.models.chatterbox.scripts',
                     'mlx_audio.tts.models.chatterbox.scripts.convert', 'backend.mcp_server.events']:
            self.assertTrue(PROFILE['keep_module'](name), name)
        for name in ['mlx/lib/mlx.metallib', 'piper_phonemize/espeak-ng-data/en_dict']:
            self.assertTrue(PROFILE['keep_data'](name), name)
        for name in ['backend.mcp_server.server', 'backend.routes.captures',
                     'mlx_audio.stt.models.whisper', 'zipvoice.bin.train_zipvoice',
                     'qwen_tts.cli.demo', 'gradio', 'perth', 'kokoro', 'tada',
                     'chatterbox.tts_turbo', 'mlx_audio.tts.models.chatterbox_turbo']:
            self.assertFalse(PROFILE['keep_module'](name), name)

    def test_unavailable_engines_cannot_reuse_cached_backend_or_remap(self):
        namespace = source_functions(Path('backends/__init__.py'),
                                    {'engine_unavailable_reason', 'get_tts_backend_for_engine'}, {
            'os': os, 'Optional': Optional, 'TTSBackend': object,
            'get_backend_type': lambda: 'mlx', 'is_intel_mac': lambda: False,
            '_tts_backends': {'kokoro': object(), 'tada': object(), 'chatterbox_turbo': object()},
            '_tts_backends_lock': threading.Lock(),
        })
        with patch.dict(os.environ, {'VOICEBOX_RUNTIME_PROFILE': 'polymath'}):
            for engine in ['kokoro', 'tada', 'chatterbox_turbo']:
                with self.assertRaisesRegex(ValueError, 'not included'):
                    namespace['get_tts_backend_for_engine'](engine)
            for engine in PROFILE['RETAINED_ENGINES']:
                sentinel = object()
                namespace['_tts_backends'][engine] = sentinel
                self.assertIs(namespace['get_tts_backend_for_engine'](engine), sentinel)
            namespace['get_backend_type'] = lambda: 'pytorch'
            with self.assertRaisesRegex(ValueError, 'MLX on Apple Silicon'):
                namespace['get_tts_backend_for_engine']('chatterbox')

    def test_lux_and_qwen_factories_preserve_requested_engine(self):
        namespace = source_functions(Path('backends/__init__.py'),
                                    {'get_tts_backend_for_engine'}, {
            'TTSBackend': object, 'engine_unavailable_reason': lambda engine: None,
            'get_backend_type': lambda: 'mlx', '_tts_backends': {},
            '_tts_backends_lock': threading.Lock(), '__package__': 'backend.backends',
        })
        modules = {}
        for name, class_name, engine in [
            ('mlx_backend', 'MLXTTSBackend', 'qwen'),
            ('luxtts_backend', 'LuxTTSBackend', 'luxtts'),
            ('chatterbox_mlx_backend', 'ChatterboxMLXTTSBackend', 'chatterbox'),
        ]:
            module = ModuleType('backend.backends.' + name)
            setattr(module, class_name, lambda value=engine: SimpleNamespace(engine=value))
            modules[module.__name__] = module
        with patch.dict(sys.modules, modules):
            for engine in ['qwen', 'luxtts', 'chatterbox']:
                self.assertEqual(namespace['get_tts_backend_for_engine'](engine).engine, engine)

    def test_retained_engine_initializers_do_not_import_excluded_modules(self):
        site = SOURCE / 'venv/lib/python3.12/site-packages'
        if not site.is_dir():
            self.skipTest('Read-only installed-source check requires the isolated build venv')

        def eager(nodes):
            for node in nodes:
                if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
                    continue
                yield node
                for attribute in ('body', 'orelse', 'finalbody'):
                    children = getattr(node, attribute, None)
                    if isinstance(children, list):
                        yield from eager(children)
                for handler in getattr(node, 'handlers', []):
                    yield from eager(handler.body)

        checked = 0
        for root in ('mlx_audio/tts/models/qwen3_tts', 'mlx_audio/tts/models/chatterbox',
                     'qwen_tts', 'zipvoice', 'linacodec', 'omnivoice'):
            for path in (site / root).rglob('__init__.py'):
                relative = path.relative_to(site)
                if not PROFILE['keep_data'](str(relative)):
                    continue
                checked += 1
                package = '.'.join(relative.parts[:-1])
                for node in eager(ast.parse(path.read_text()).body):
                    names = []
                    if isinstance(node, ast.Import):
                        names = [alias.name for alias in node.names]
                    elif isinstance(node, ast.ImportFrom):
                        name = (importlib.util.resolve_name('.' * node.level + (node.module or ''), package)
                                if node.level else (node.module or ''))
                        names = [name] + [name + '.' + alias.name for alias in node.names]
                    for name in names:
                        self.assertTrue(PROFILE['keep_module'](name), f'{relative} imports excluded {name}')
        self.assertGreaterEqual(checked, 6)

    def test_mcp_package_initialization_does_not_import_agent_server(self):
        namespace = {'__package__': 'backend.mcp_server'}
        exec(compile((SOURCE / 'mcp_server/__init__.py').read_text(), 'mcp_server/__init__.py', 'exec'), namespace)
        self.assertTrue(callable(namespace['mount_into']))

    def test_environment_reuse_requires_exact_recorded_dependencies(self):
        freeze = 'pip==25.0.1\ntorch==2.15.0\n'
        digest = hashlib.sha256(freeze.encode()).hexdigest()
        previous = {
            'source_commit': 'reviewed-source', 'packaging_profile': 'polymath-tts-selected-engines',
            'input_lock_sha256': 'reviewed-lock', 'dependency_freeze_sha256': digest,
            'install_profile_sha256': digest,
        }
        def reusable(version='3.12', actual=freeze, recorded=freeze, receipt=None, install=freeze):
            return PROFILE['can_reuse_environment'](
                version, actual, recorded, previous if receipt is None else receipt,
                install, 'reviewed-source', 'reviewed-lock')
        self.assertTrue(reusable())
        self.assertFalse(reusable(version='3.13'))
        self.assertFalse(reusable(actual=freeze + 'unused==1.0\n'))
        self.assertFalse(reusable(actual='pip==25.0.1\n'))
        self.assertFalse(reusable(recorded=freeze.replace('2.15.0', '2.14.0')))
        self.assertFalse(reusable(install=freeze + 'new-dependency==1.0\n'))
        for field in previous:
            self.assertFalse(reusable(receipt={**previous, field: 'changed'}), field)

    def test_install_profile_retains_pinned_engine_dependencies(self):
        freeze = '\n'.join(name + '==1.0' for name in PROFILE['REQUIRED_DISTRIBUTIONS'] | PROFILE['OMITTED_DISTRIBUTIONS'])
        installed, omitted = PROFILE['install_profile'](freeze)
        self.assertEqual(set(omitted), PROFILE['OMITTED_DISTRIBUTIONS'])
        for name in PROFILE['REQUIRED_DISTRIBUTIONS']:
            self.assertIn(name + '==1.0', installed)
        with self.assertRaises(ValueError):
            PROFILE['install_profile']('torch==1.0\n')


if __name__ == '__main__':
    unittest.main()
