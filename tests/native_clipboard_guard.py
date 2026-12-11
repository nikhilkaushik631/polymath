"""Bounded synthetic Copy check; preserve complete pasteboard items in RAM only.

Importing this module performs no native action. The guard process snapshots all
available item/type data before changing anything. It restores after the expected
synthetic Copy. If Copy never arrives, the original clipboard is left untouched. A different clipboard
update is left untouched and reported as a failure. Identical first updates are
not distinguishable through pasteboard APIs alone. No clipboard bytes are logged
or written to disk. Unsupported/promised or oversized data aborts before mutation.
"""
import json
import os
import selectors
import subprocess


SCRIPT = r'''
ObjC.import('AppKit');
function emit(value) {
    $.NSFileHandle.fileHandleWithStandardOutput.writeData(
        $(JSON.stringify(value) + '\n').dataUsingEncoding($.NSUTF8StringEncoding));
}
function run(argv) {
    const isolated = argv[1] === 'isolated-self-test';
    const board = isolated ? $.NSPasteboard.pasteboardWithName($('Polymath-reference-copy-test-' + Date.now())) : $.NSPasteboard.generalPasteboard;
    if (isolated) {
        const samples = $.NSMutableArray.alloc.init;
        for (const value of ['Synthetic café first', 'Synthetic second']) {
            const item = $.NSPasteboardItem.alloc.init;
            item.setStringForType($(value), $.NSPasteboardTypeString);
            item.setStringForType($('<p>' + value + '</p>'), $('public.html'));
            samples.addObject(item);
        }
        board.clearContents;
        if (!board.writeObjects(samples)) throw Error('Named pasteboard fixture failed');
    }
    const expected = argv[0];
    const originalCount = Number(board.changeCount), saved = [], items = board.pasteboardItems;
    let bytes = 0, restored = false, matched = false, observedCount = originalCount;
    if (Number(items.count) > 32) throw Error('Too many pasteboard items; untouched');
    for (let i = 0; i < Number(items.count); i++) {
        const item = items.objectAtIndex(i), types = item.types, values = [];
        if (Number(types.count) > 64) throw Error('Too many pasteboard types; untouched');
        for (let j = 0; j < Number(types.count); j++) {
            const type = types.objectAtIndex(j), data = item.dataForType(type);
            if (data.isNil()) throw Error('Unavailable pasteboard data; untouched');
            bytes += Number(data.length);
            if (bytes > 16 * 1024 * 1024) throw Error('Pasteboard exceeds memory budget; untouched');
            values.push([type, data.copy]);
        }
        saved.push(values);
    }
    // Prepare every replacement item before native Copy; no marker or other
    // clipboard mutation is needed to observe the app's next change.
    const copies = $.NSMutableArray.alloc.init;
    for (const values of saved) {
        const item = $.NSPasteboardItem.alloc.init;
        for (const pair of values) {
            if (!item.setDataForType(pair[1], pair[0])) throw Error('Could not prepare restoration; untouched');
        }
        copies.addObject(item);
    }
    if (Number(board.changeCount) !== originalCount) throw Error('Pasteboard changed during snapshot; untouched');
    emit({ready: true});
    if (isolated) {
        board.clearContents;
        board.setStringForType($(expected), $.NSPasteboardTypeString);
    }
    const deadline = Date.now() + 30000;
    while (Date.now() < deadline) {
        observedCount = Number(board.changeCount);
        if (observedCount !== originalCount) {
            const text = board.stringForType($.NSPasteboardTypeString);
            matched = !text.isNil() && ObjC.unwrap(text) === expected;
            break;
        }
        $.NSThread.sleepForTimeInterval(0.1);
    }
    // A later change, even to the same text, is left alone. Identical content
    // written as the first observed change cannot be attributed by pasteboard
    // APIs alone; input remains guarded to the owned foreground app.
    if (matched && Number(board.changeCount) === observedCount) {
        board.clearContents;
        if (saved.length && !board.writeObjects(copies)) throw Error('Pasteboard restoration failed');
        const recovered = board.pasteboardItems;
        restored = Number(recovered.count) === saved.length;
        for (let i = 0; restored && i < saved.length; i++) {
            const item = recovered.objectAtIndex(i);
            restored = Number(item.types.count) === saved[i].length;
            for (const pair of saved[i]) {
                const actual = item.dataForType(pair[0]);
                restored = restored && !actual.isNil() && Boolean(actual.isEqualToData(pair[1]));
            }
        }
    } else if (Number(board.changeCount) === originalCount) {
        restored = true; // No Copy arrived; the original contents were untouched.
    }
    emit({matchesSynthetic: matched, restored: restored});
    if (isolated) board.releaseGlobally;
}
'''


class ClipboardGuard:
    def __init__(self, expected, *, isolated_self_test=False):
        self.process = subprocess.Popen(
            ['/usr/bin/osascript', '-l', 'JavaScript', '-e', SCRIPT, expected,
             'isolated-self-test' if isolated_self_test else 'general'],
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True,
        )
        self.result = None

    def ready(self):
        with selectors.DefaultSelector() as selector:
            selector.register(self.process.stdout, selectors.EVENT_READ)
            if not selector.select(timeout=10):
                # Before ready, the guard performs reads and constructs local
                # objects only. It has never changed the system pasteboard.
                self.process.kill()
                self.process.wait(timeout=5)
                raise AssertionError('Clipboard snapshot did not become ready; no Copy click posted')
        # Read only the first line, without TextIO read-ahead swallowing the
        # final status before communicate() drains the pipe.
        line = bytearray()
        while len(line) < 128:
            byte = os.read(self.process.stdout.fileno(), 1)
            if not byte or byte == b'\n':
                break
            line.extend(byte)
        if not line or json.loads(line) != {'ready': True}:
            raise AssertionError('Clipboard snapshot was unavailable; no Copy click posted')

    def finish(self):
        if self.result is None:
            stdout, _ = self.process.communicate(timeout=35)
            lines = [json.loads(line) for line in stdout.splitlines() if line.strip()]
            self.result = lines[-1] if lines else {}
        if self.process.returncode or self.result != {'matchesSynthetic': True, 'restored': True}:
            raise AssertionError('Synthetic Copy or complete clipboard restoration failed; no clipboard contents recorded')
        return self.result


if __name__ == '__main__':
    import argparse
    parser = argparse.ArgumentParser(description='Verify snapshot/restore using a private named pasteboard only.')
    parser.add_argument('--self-test', action='store_true', required=True)
    parser.parse_args()
    guard = ClipboardGuard('Synthetic copied reference', isolated_self_test=True)
    guard.ready()
    print(json.dumps(guard.finish()))
