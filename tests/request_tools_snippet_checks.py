#!/usr/bin/env python3
"""Check reviewed request goldens with local stubs, never real HTTP clients."""
import argparse
import datetime
import hashlib
import json
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
CATALOGUE = ROOT / "docs/testing/utilities-request-tools.json"
SOURCE = ROOT / "crates/local-tools/src/request_tools.rs"

JS_CHECK = r'''
const vm = require('node:vm');
const assert = require('node:assert/strict');
let input = '';
process.stdin.on('data', value => input += value);
process.stdin.on('end', async () => {
  try {
    for (const item of JSON.parse(input)) {
      let captured;
      const context = vm.createContext({
        fetch: async (url, config) => {
          captured = {url, ...config}; return {text: async () => ''};
        },
        axios: {request: async config => {captured = config; return {data: ''};}},
        console: {log: () => {}},
      }, {codeGeneration: {strings: false, wasm: false}});
      const code = item.expectedEquals.replace(/^import axios from "axios";\n/, '');
      await new vm.Script('(async () => {' + code + '})()')
        .runInContext(context, {timeout: 1000});
      const parameters = item.parameters;
      assert.equal(captured.url, item.input);
      assert.equal(captured.method, parameters.method);
      assert.deepEqual(JSON.parse(JSON.stringify(captured.headers)), JSON.parse(parameters.headers));
      const body = item.id === 'axios-generator' ? captured.data : captured.body;
      assert.equal(body ?? '', parameters.body);
      if (item.id === 'axios-generator') {
        assert.equal(captured.transformRequest[0](parameters.body), parameters.body);
      }
    }
  } catch (error) {
    console.error(String(error)); process.exitCode = 1;
  }
});
'''


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    node = shutil.which("node")
    if node is None:
        raise SystemExit("An existing Node executable is required; nothing is installed.")
    if CATALOGUE.stat().st_size > 256 * 1024:
        raise SystemExit("Catalogue exceeds the reviewed 256 KiB bound.")
    cases = json.loads(CATALOGUE.read_text())["cases"]
    shell_cases = [case for case in cases if case["expectedExtension"] == "sh"]
    js_cases = [case for case in cases if case["expectedExtension"] == "js"]
    if (len(shell_cases), len(js_cases)) != (7, 6):
        raise SystemExit("Fixture scope changed; review it before executing these local stub checks.")
    for case in shell_cases:
        # Only the reviewed fixed catalogue is accepted; clients are shell functions
        # and PATH is empty of executables. Shell printf is the sole stub action.
        script = ('curl() { printf "%s\\0" "$@"; }; '
                  'http() { printf "%s\\0" "$@"; };\n' + case["expectedEquals"])
        result = subprocess.run(["/bin/sh", "-c", script], capture_output=True,
                                env={"PATH": "/nonexistent"}, timeout=3, check=True)
        assert not result.stderr, result.stderr
        argv = result.stdout.decode().split("\0")[:-1]
        parameters = case["parameters"]
        method = parameters.get("method", "GET")
        body = parameters.get("body", "")
        headers = json.loads(parameters.get("headers", "{}"))
        if case["id"] == "curl-generator":
            expected = ["--globoff", "--head"] if method == "HEAD" else ["--globoff", "--request", method]
            expected += ["--url", case["input"]]
            for name, value in sorted(headers.items()):
                expected += ["--header", name + ";" if not value else name + ": " + value]
            if body:
                expected += ["--data-raw", body]
        elif case["id"] == "httpie-generator":
            expected = ["--ignore-stdin"] + (["--raw=" + body] if body else [])
            expected += ["--", method, case["input"]]
            expected += [name + ";" if not value else name + ":" + value
                         for name, value in sorted(headers.items())]
        else:
            raise AssertionError("Unreviewed shell generator")
        assert argv == expected, (case["id"], argv, expected)
    for case in js_cases:
        subprocess.run([node, "--check", "--input-type=module"],
                       input=case["expectedEquals"], capture_output=True,
                       text=True, timeout=3, check=True)
    subprocess.run([node, "-e", JS_CHECK], input=json.dumps(js_cases),
                   capture_output=True, text=True, timeout=10, check=True)
    report = {
        "recordedAtUtc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "status": "passed",
        "shellArgvChecks": len(shell_cases), "javascriptSyntaxChecks": len(js_cases),
        "javascriptStubChecks": len(js_cases),
        "node": {"path": node, "version": subprocess.check_output([node, "--version"], text=True).strip()},
        "sourceIdentities": [{"path": str(path.relative_to(ROOT)), "sha256": sha256(path)}
                             for path in [Path(__file__).resolve(), CATALOGUE, SOURCE]],
        "limitations": [
            "Checks reviewed golden snippets, not executed Rust generator output.",
            "Shell clients are argument-capture functions; HTTPie/cURL option parsing and transport are not executed.",
            "JavaScript imports are syntax-checked; configuration execution uses VM stubs without fetch/Axios network implementations.",
            "No downloads, HTTP requests, Cargo builds or native app launches; browser CORS and real-client default behavior remain unverified.",
        ],
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=2) + "\n")
    print(f"Passed {len(shell_cases)} shell and {len(js_cases)} JavaScript golden checks: {args.output}")


if __name__ == "__main__":
    main()
