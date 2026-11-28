#!/usr/bin/env python3
"""Exercise the runtime MCP gate without importing ML dependencies or starting a server."""

import ast
import asyncio
import builtins
from contextlib import asynccontextmanager
import hashlib
import logging
import os
from pathlib import Path
import subprocess
from types import SimpleNamespace
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT.parent / "voicebox"


class RuntimeGateTests(unittest.TestCase):
    def exercise(self, setting):
        events = []

        async def startup(app):
            events.append("voice-start")

        async def shutdown():
            events.append("voice-stop")

        @asynccontextmanager
        async def mcp_lifespan(app):
            events.append("mcp-start")
            try:
                yield
            finally:
                events.append("mcp-stop")

        def compose(first, second):
            @asynccontextmanager
            async def combined(app):
                async with first(app), second(app):
                    yield
            return combined

        class App:
            def __init__(self, **kwargs):
                self.lifespan = kwargs["lifespan"]
                self.mounts = []
                self.middleware = []

            def mount(self, path, app):
                self.mounts.append(path)

            def add_middleware(self, value):
                self.middleware.append(value)

        def build():
            events.append("mcp-build")
            return SimpleNamespace(http_app=lambda **kwargs: SimpleNamespace(
                router=SimpleNamespace(lifespan_context=mcp_lifespan)))

        def import_module(name, *args, **kwargs):
            events.append("import:" + name)
            if name == "mcp_server.server":
                return SimpleNamespace(build_mcp_server=build, compose_lifespan=compose)
            if name == "mcp_server.context":
                return SimpleNamespace(ClientIdMiddleware="mcp-client")
            raise AssertionError(f"Unexpected factory import: {name}")

        tree = ast.parse((SOURCE / "backend/app.py").read_text())
        factory = next(node for node in tree.body if isinstance(node, ast.FunctionDef)
                       and node.name == "create_app")
        namespace = {"FastAPI": App, "os": os, "asynccontextmanager": asynccontextmanager,
                     "_run_startup": startup, "_run_shutdown": shutdown, "__version__": "test",
                     "configure_request_security": lambda app: events.append("security"),
                     "register_routers": lambda app: events.append("voice-routes"),
                     "_mount_frontend": lambda app: events.append("frontend"),
                     "logger": logging.getLogger(__name__),
                     "__builtins__": dict(vars(builtins), __import__=import_module)}
        environment = {} if setting is None else {"VOICEBOX_MCP_ENABLED": setting}
        with patch.dict(os.environ, environment, clear=True):
            exec(compile(ast.Module(body=[factory], type_ignores=[]), "app.py", "exec"), namespace)
            app = namespace["create_app"]()

        async def run():
            async with app.lifespan(app):
                events.append("serving")
        asyncio.run(run())
        return app, events

    def test_disabled_skips_all_mcp_work_but_preserves_voice_lifecycle(self):
        for setting in ("0", "false", "off", "", "unexpected"):
            with self.subTest(setting=setting):
                app, events = self.exercise(setting)
                self.assertEqual(app.mounts, [])
                self.assertEqual(app.middleware, [])
                self.assertEqual(events, ["security", "voice-routes", "frontend",
                                          "voice-start", "serving", "voice-stop"])

    def test_standalone_default_and_explicit_enable_keep_mcp_lifecycle(self):
        for setting in (None, "1", " TRUE "):
            with self.subTest(setting=setting):
                app, events = self.exercise(setting)
                self.assertEqual(app.mounts, ["/mcp"])
                self.assertEqual(app.middleware, ["mcp-client"])
                self.assertEqual(events[-5:], ["voice-start", "mcp-start", "serving",
                                               "mcp-stop", "voice-stop"])

    def test_build_accepts_only_reviewed_patch(self):
        recipe = (ROOT / "packaging/voicebox-build.sh").read_text().split("<<'PY'\n", 1)[1].rsplit("\nPY", 1)[0]
        tree = ast.parse(recipe)
        check = next(node for node in tree.body if isinstance(node, ast.FunctionDef)
                     and node.name == "verify_local_patch")
        namespace = {"hashlib": hashlib, "subprocess": subprocess}
        exec(compile(ast.Module(body=[check], type_ignores=[]), "recipe", "exec"), namespace)
        verify = namespace["verify_local_patch"]
        patch_file = ROOT / "packaging/voicebox-local-runtime.patch"
        self.assertEqual(verify(SOURCE, patch_file), hashlib.sha256(patch_file.read_bytes()).hexdigest())
        with patch.object(subprocess, "check_output", return_value=b"different source change"):
            with self.assertRaises(SystemExit):
                verify(SOURCE, patch_file)
        with patch.object(subprocess, "run", return_value=SimpleNamespace(returncode=1)):
            with self.assertRaises(SystemExit):
                verify(SOURCE, patch_file)


if __name__ == "__main__":
    unittest.main()
