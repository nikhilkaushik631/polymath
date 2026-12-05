using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Web.Script.Serialization;
using System.Windows.Automation;

internal static class PolymathWindowsActions
{
    private const int ReadId = 1, ReaderId = 2;
    private const uint HotkeyMessage = 0x0312, RemoveMessage = 1;
    private const uint Alt = 1, Control = 2, Shift = 4, NoRepeat = 0x4000;
    private const int MaxSelectionBytes = 64 * 1024;
    private const int MaxSelectionRanges = 32;
    private const int SelectionTimeoutMs = 1500;
    private const int ProviderTimeoutExitCode = 75;
    private static readonly UTF8Encoding Utf8 = new UTF8Encoding(false, true);
    private static readonly JavaScriptSerializer Json = new JavaScriptSerializer();

    private static int Main(string[] args)
    {
        Console.OutputEncoding = Utf8;
        try
        {
            if (args.Length == 1 && args[0] == "--self-test")
            {
                SelfTest();
                return 0;
            }
            if (args.Length == 1 && args[0] == "--self-test-timeout")
            {
                Selection.TestTimeout();
                return 1;
            }
            int parentId;
            if (args.Length != 4 || args[0] != "--actions" || !int.TryParse(args[1], out parentId) || parentId <= 0)
                return 2;
            using (var parent = Process.GetProcessById(parentId))
                Run(parent, args[2], args[3]);
            return 0;
        }
        catch (ProviderTimeoutException) { return ProviderTimeoutExitCode; }
        catch (Exception error)
        {
            if (args.Length == 1 && args[0] == "--self-test") Console.Error.WriteLine(error.Message);
            if (!(error is ArgumentException || error is IOException || error is Win32Exception || error is InvalidOperationException)) throw;
            return 1;
        }
    }

    private sealed class Command
    {
        internal string ReadShortcut, ReaderShortcut;
        internal bool? Reading;
        internal bool Quit;

        internal static Command Parse(string line)
        {
            if (line.Length > 8192) return null;
            try
            {
                var fields = new JavaScriptSerializer().Deserialize<Dictionary<string, object>>(line);
                if (fields == null) return null;
                object read, reader, reading, quit;
                return new Command {
                    ReadShortcut = fields.TryGetValue("readShortcut", out read) ? read as string : null,
                    ReaderShortcut = fields.TryGetValue("readerShortcut", out reader) ? reader as string : null,
                    Reading = fields.TryGetValue("reading", out reading) ? ReadingActive(reading) : null,
                    Quit = fields.TryGetValue("quit", out quit) && true.Equals(quit)
                };
            }
            catch (ArgumentException) { return null; }
            catch (InvalidOperationException) { return null; }
        }

        private static bool? ReadingActive(object reading)
        {
            var state = reading as Dictionary<string, object>;
            if (state == null) return null;
            object phase, active;
            if (state.TryGetValue("phase", out phase) && phase is string)
                return (string)phase == "preparing" || (string)phase == "speaking";
            if (state.TryGetValue("active", out active) && active is bool) return (bool)active;
            return null;
        }
    }

    private sealed class Chord
    {
        internal readonly uint Modifiers, Key;

        private Chord(uint modifiers, uint key) { Modifiers = modifiers; Key = key; }

        internal static Chord Parse(string text)
        {
            if (string.IsNullOrEmpty(text) || text.Length > 40) return null;
            string[] parts = text.Split('+');
            if (parts.Length < 2 || parts.Length > 4) return null;
            uint modifiers = 0;
            foreach (string part in parts.Take(parts.Length - 1))
            {
                uint flag;
                switch (part)
                {
                    case "ctrl": flag = Control; break;
                    case "option": flag = Alt; break;
                    case "shift": flag = Shift; break;
                    default: return null;
                }
                if ((modifiers & flag) != 0) return null;
                modifiers |= flag;
            }
            string key = parts[parts.Length - 1].ToUpperInvariant();
            if (key.Length != 1 || !((key[0] >= 'A' && key[0] <= 'Z') || (key[0] >= '0' && key[0] <= '9')))
                return null;
            return new Chord(modifiers, key[0]);
        }

        internal bool IsGlobal()
        {
            if ((Modifiers & (Modifiers - 1)) == 0) return false;
            // These Ctrl+Shift combinations already serve editing, navigation,
            // printing, or document shortcuts in common Windows applications.
            return Modifiers != (Control | Shift) || "0123456789ACFLOPTNRSVWXYZ".IndexOf((char)Key) < 0;
        }

        internal bool SameAs(Chord other) { return other != null && Modifiers == other.Modifiers && Key == other.Key; }

        internal bool MatchesMessage(IntPtr value)
        {
            var bits = unchecked((uint)value.ToInt64());
            return (bits & 15) == Modifiers && (bits >> 16) == Key;
        }

        internal string Display()
        {
            return ((Modifiers & Control) != 0 ? "Ctrl+" : "") + ((Modifiers & Alt) != 0 ? "Alt+" : "")
                + ((Modifiers & Shift) != 0 ? "Shift+" : "") + (char)Key;
        }
    }

    private sealed class Hotkeys : IDisposable
    {
        internal Chord Read, Reader;

        internal void Configure(string readText, string readerText)
        {
            var requestedRead = Chord.Parse(readText);
            var requestedReader = Chord.Parse(readerText);
            var read = requestedRead != null && requestedRead.IsGlobal() ? requestedRead : null;
            var reader = requestedReader != null && requestedReader.IsGlobal() ? requestedReader : null;
            var conflict = read != null && read.SameAs(reader);
            if (conflict) reader = null;
            if (Reader != null && !Reader.SameAs(reader)) { UnregisterHotKey(IntPtr.Zero, ReaderId); Reader = null; }
            if (Read != null && !Read.SameAs(read)) { UnregisterHotKey(IntPtr.Zero, ReadId); Read = null; }

            Register(ReadId, read, ref Read, UnavailableStatus(readText, requestedRead, false));
            Register(ReaderId, reader, ref Reader, conflict
                ? "Reader's shortcut is already assigned to Read aloud."
                : UnavailableStatus(readerText, requestedReader, true));
        }

        private static string UnavailableStatus(string text, Chord chord, bool reader)
        {
            if (string.IsNullOrEmpty(text) || text == "disabled") return "Global shortcut is off.";
            if (reader && chord != null && !chord.IsGlobal())
                return chord.Display() + " is available only inside Polymath. Choose an unreserved multi-modifier shortcut for global use.";
            return "Choose two of Ctrl, Alt and Shift with an unreserved letter or number.";
        }

        private static void Register(int id, Chord requested, ref Chord registered, string unavailable)
        {
            string statusKind = id == ReadId ? "readHotkeyStatus" : "readerHotkeyStatus";
            if (requested == null) { Status(statusKind, unavailable); return; }
            if (registered == null)
            {
                if (!RegisterHotKey(IntPtr.Zero, id, requested.Modifiers | NoRepeat, requested.Key))
                {
                    int error = Marshal.GetLastWin32Error();
                    Status(statusKind, error == 1409
                        ? requested.Display() + " is already in use."
                        : "Windows could not register " + requested.Display() + " (error " + error + ").");
                    return;
                }
                registered = requested;
            }
            Status(statusKind, "Ready - " + requested.Display() + " while Polymath is running.");
        }

        public void Dispose()
        {
            if (Read != null) UnregisterHotKey(IntPtr.Zero, ReadId);
            if (Reader != null) UnregisterHotKey(IntPtr.Zero, ReaderId);
        }
    }

    private static void Run(Process parent, string readShortcut, string readerShortcut)
    {
        var commands = new ConcurrentQueue<Command>();
        var input = new Thread(() => ReadCommands(commands)) { IsBackground = true };
        input.Start();
        Message message;
        PeekMessage(out message, IntPtr.Zero, HotkeyMessage, HotkeyMessage, 0);
        using (var keys = new Hotkeys())
        using (var focus = new FocusWatcher())
        {
            keys.Configure(readShortcut, readerShortcut);
            if (keys.Read != null) focus.Start();
            bool reading = false;
            Selection pending = null;
            while (!parent.HasExited)
            {
                Command command;
                while (commands.TryDequeue(out command))
                {
                    if (command.Quit) return;
                    if (command.Reading.HasValue) reading = command.Reading.Value;
                    var nextRead = command.ReadShortcut ?? readShortcut;
                    var nextReader = command.ReaderShortcut ?? readerShortcut;
                    if (nextRead != readShortcut || nextReader != readerShortcut)
                    {
                        if (pending != null && nextRead != readShortcut) pending.Discarded = true;
                        readShortcut = nextRead;
                        readerShortcut = nextReader;
                        keys.Configure(readShortcut, readerShortcut);
                        if (keys.Read != null) focus.Start();
                    }
                }
                while (PeekMessage(out message, IntPtr.Zero, HotkeyMessage, HotkeyMessage, RemoveMessage))
                {
                    if (parent.HasExited) return;
                    int id = message.WParam.ToInt32();
                    if (id == ReaderId && keys.Reader != null && keys.Reader.MatchesMessage(message.LParam))
                        Emit(new { kind = "openReader" });
                    else if (id == ReadId && keys.Read != null && keys.Read.MatchesMessage(message.LParam))
                    {
                        if (reading)
                        {
                            if (pending != null) pending.Discarded = true;
                            Emit(new { kind = "stopReading" });
                        }
                        else if (pending == null)
                        {
                            pending = Selection.Start(focus.Generation);
                            if (pending == null)
                                Status("readHotkeyStatus", "Windows could not verify a stable selection. Try again or use in-app Read aloud.");
                        }
                    }
                }
                if (pending != null && pending.Poll(parent, reading)) pending = null;
                Thread.Sleep(25);
            }
        }
    }

    private static void ReadCommands(ConcurrentQueue<Command> commands)
    {
        try
        {
            string line;
            while ((line = Console.ReadLine()) != null)
            {
                var command = Command.Parse(line);
                if (command != null) commands.Enqueue(command);
            }
        }
        catch (IOException) { }
        finally { commands.Enqueue(new Command { Quit = true }); }
    }

    private sealed class ProviderTimeoutException : Exception { }

    private sealed class FocusGeneration
    {
        private int value;
        internal volatile bool Ready;

        internal int Current { get { return Volatile.Read(ref value); } }
        internal void Changed() { Interlocked.Increment(ref value); }
        internal bool Matches(int expected) { return Ready && Current == expected; }
    }

    private sealed class FocusWatcher : IDisposable
    {
        internal readonly FocusGeneration Generation = new FocusGeneration();
        private readonly object stop = new object();
        private bool started, stopped;

        internal void Start()
        {
            if (started) return;
            started = true;
            var thread = new Thread(Watch) { IsBackground = true };
            thread.SetApartmentState(ApartmentState.MTA);
            thread.Start();
        }

        private void Watch()
        {
            // Do not inspect or retain the element delivered to the callback.
            AutomationFocusChangedEventHandler changed = (sender, args) => Generation.Changed();
            try
            {
                Automation.AddAutomationFocusChangedEventHandler(changed);
                try
                {
                    lock (stop)
                    {
                        Generation.Ready = !stopped;
                        while (!stopped) Monitor.Wait(stop);
                    }
                }
                finally
                {
                    Generation.Ready = false;
                    Automation.RemoveAutomationFocusChangedEventHandler(changed);
                }
            }
            catch (Exception)
            {
                // If Windows cannot provide a listener, selection stays unavailable.
                Generation.Ready = false;
            }
        }

        public void Dispose()
        {
            // Never wait for UI Automation during parent/pipe shutdown.
            lock (stop)
            {
                stopped = true;
                Generation.Ready = false;
                Monitor.Pulse(stop);
            }
        }
    }

    private struct FocusSnapshot
    {
        private readonly FocusGeneration generation;
        private readonly int expected;
        internal readonly NativeFocus Native;

        internal FocusSnapshot(FocusGeneration generation, int expected, NativeFocus native)
        {
            this.generation = generation;
            this.expected = expected;
            Native = native;
        }

        internal bool Matches(NativeFocus current) { return Native.Matches(current) && generation.Matches(expected); }
        internal bool IsCurrent() { return generation != null && generation.Matches(expected) && Matches(NativeFocus.Current()); }
    }

    private sealed class Selection
    {
        private readonly Task<string> query;
        private readonly FocusSnapshot origin;
        private readonly Stopwatch timer = Stopwatch.StartNew();
        internal bool Discarded;

        private Selection(FocusSnapshot origin, Task<string> query)
        {
            this.origin = origin;
            this.query = query;
        }

        internal static Selection Start(FocusGeneration generation)
        {
            var expected = generation.Current;
            if (!generation.Matches(expected)) return null;
            var origin = new FocusSnapshot(generation, expected, NativeFocus.Current());
            if (!origin.Matches(origin.Native)) return null;
            return new Selection(origin, Task.Run(() => ReadSelection(origin)));
        }

        internal bool Poll(Process parent, bool reading)
        {
            if (!query.IsCompleted)
            {
                if (timer.ElapsedMilliseconds < SelectionTimeoutMs) return false;
                Status("readHotkeyStatus", "The foreground app did not provide its text selection in time. Try a different app.");
                // An unresponsive provider call cannot be cancelled safely. Exit so
                // Polymath can restart with no lingering provider thread.
                throw new ProviderTimeoutException();
            }
            if (query.IsFaulted)
            {
                // Observing the exception releases the failed provider request.
                query.Exception.Handle(_ => true);
            }
            if (!Discarded && !reading && !parent.HasExited)
            {
                var message = query.Status == TaskStatus.RanToCompletion ? query.Result : null;
                if (message != null && origin.IsCurrent()) Console.WriteLine(message);
                else Status("readHotkeyStatus", "Select readable text in an app that provides accessible text selection.");
            }
            return true;
        }

        internal static void TestTimeout()
        {
            var stalled = new TaskCompletionSource<string>();
            var pending = new Selection(new FocusSnapshot(), stalled.Task);
            using (var parent = Process.GetCurrentProcess())
            {
                // Cancelling the selection must not conceal an unresponsive provider.
                pending.Discarded = true;
                while (!pending.Poll(parent, false)) Thread.Sleep(25);
            }
        }
    }

    private struct NativeFocus
    {
        internal readonly IntPtr Window, Focus;
        internal readonly uint Process;

        internal NativeFocus(IntPtr window, IntPtr focus, uint process) { Window = window; Focus = focus; Process = process; }

        internal static NativeFocus Current()
        {
            var window = GetForegroundWindow();
            uint owner;
            if (window == IntPtr.Zero) return new NativeFocus();
            var thread = GetWindowThreadProcessId(window, out owner);
            var info = new GuiThreadInfo { Size = (uint)Marshal.SizeOf(typeof(GuiThreadInfo)) };
            uint focusedOwner;
            if (thread == 0 || !GetGUIThreadInfo(thread, ref info) || (info.Flags & 0x1e) != 0 || info.Focus == IntPtr.Zero
                || (info.Focus != window && !IsChild(window, info.Focus))
                || GetWindowThreadProcessId(info.Focus, out focusedOwner) == 0 || focusedOwner != owner
                || GetForegroundWindow() != window) return new NativeFocus();
            return new NativeFocus(window, info.Focus, owner);
        }

        internal bool Matches(NativeFocus other)
        {
            return Window != IntPtr.Zero && Focus != IntPtr.Zero && Process != 0
                && Window == other.Window && Focus == other.Focus && Process == other.Process;
        }
    }

    private sealed class AccessibleFocus
    {
        private readonly NativeFocus native;
        private readonly int[] runtimeId;
        private readonly int type;

        internal AccessibleFocus(NativeFocus native, int[] runtimeId, int type)
        {
            this.native = native;
            this.runtimeId = runtimeId;
            this.type = type;
        }

        internal static AccessibleFocus Read(NativeFocus expected, AutomationElement element)
        {
            if (element == null || !expected.Matches(NativeFocus.Current())) return null;
            var properties = element.Current;
            if (properties.ProcessId != expected.Process || !properties.HasKeyboardFocus || !properties.IsEnabled || properties.IsPassword)
                return null;
            var identity = element.GetRuntimeId();
            var control = properties.ControlType;
            if (identity == null || identity.Length == 0 || control == null || !expected.Matches(NativeFocus.Current()))
                return null;
            return new AccessibleFocus(expected, identity, control.Id);
        }

        internal bool Matches(AccessibleFocus other)
        {
            return other != null && type == other.type && native.Matches(other.native)
                && runtimeId != null && other.runtimeId != null && runtimeId.SequenceEqual(other.runtimeId);
        }
    }

    private static string ReadSelection(FocusSnapshot origin)
    {
        if (!origin.IsCurrent()) return null;
        var element = AutomationElement.FocusedElement;
        if (!origin.IsCurrent()) return null;
        var before = AccessibleFocus.Read(origin.Native, element);
        object value;
        if (before == null || !origin.IsCurrent() || !element.TryGetCurrentPattern(TextPattern.Pattern, out value)) return null;
        if (!origin.IsCurrent()) return null;
        var ranges = ((TextPattern)value).GetSelection();
        if (ranges == null || ranges.Length == 0 || ranges.Length > MaxSelectionRanges) return null;
        var message = SelectionMessage(ranges.TakeWhile(_ => origin.IsCurrent())
            .Select(range => range.GetText(MaxSelectionBytes + 1)));
        if (!origin.IsCurrent() || !before.Matches(AccessibleFocus.Read(origin.Native, AutomationElement.FocusedElement))) return null;
        return origin.IsCurrent() ? message : null;
    }

    private static string SelectionMessage(IEnumerable<string> ranges)
    {
        var text = new StringBuilder();
        foreach (string range in ranges)
        {
            if (string.IsNullOrWhiteSpace(range)) continue;
            if (range.Length > MaxSelectionBytes - text.Length - (text.Length == 0 ? 0 : 1)) return null;
            if (text.Length != 0) text.Append('\n');
            text.Append(range);
        }
        if (text.Length == 0) return null;
        var message = new JavaScriptSerializer().Serialize(new { kind = "readSelection", text = text.ToString() });
        try { return Utf8.GetByteCount(message) <= MaxSelectionBytes ? message : null; }
        catch (EncoderFallbackException) { return null; }
    }

    private static void Emit(object value) { Console.WriteLine(Json.Serialize(value)); }
    private static void Status(string kind, string text) { Emit(new { kind = kind, text = text }); }

    private static void SelfTest()
    {
        Check(Command.Parse("{\"readShortcut\":\"ctrl+option+r\",\"readerShortcut\":\"ctrl+r\",\"reading\":{\"phase\":\"speaking\"}}").Reading == true
            && Command.Parse("{\"reading\":{\"phase\":\"idle\"}}").Reading == false
            && Command.Parse("{\"reading\":{\"active\":true}}").Reading == true && Command.Parse("{\"quit\":true}").Quit,
            "command and reading protocol");
        Check(Command.Parse("invalid json") == null && Command.Parse(new string('X', 8193)) == null, "invalid command bounds");
        var read = Chord.Parse("ctrl+option+r");
        var reordered = Chord.Parse("option+ctrl+R");
        Check(read.IsGlobal() && read.SameAs(reordered) && read.Display() == "Ctrl+Alt+R"
            && read.MatchesMessage(new IntPtr((int)('R' << 16) | 3)), "valid chord and hotkey event");
        Check(!Chord.Parse("ctrl+r").IsGlobal() && !Chord.Parse("ctrl+shift+v").IsGlobal()
            && Chord.Parse("ctrl+cmd+r") == null && Chord.Parse("ctrl+ctrl+r") == null
            && Chord.Parse("ctrl+option+delete") == null, "shortcut scope and reserved keys");
        var native = new NativeFocus(new IntPtr(1), new IntPtr(2), 10);
        var stable = new AccessibleFocus(native, new[] { 4, 20 }, 50004);
        Check(stable.Matches(new AccessibleFocus(native, new[] { 4, 20 }, 50004))
            && !stable.Matches(new AccessibleFocus(native, new[] { 4, 21 }, 50004))
            && !stable.Matches(new AccessibleFocus(new NativeFocus(new IntPtr(1), new IntPtr(3), 10), new[] { 4, 20 }, 50004))
            && !stable.Matches(new AccessibleFocus(native, new[] { 4, 20 }, 50030)), "focused field identity");
        var generation = new FocusGeneration();
        var trigger = new FocusSnapshot(generation, generation.Current, native);
        Check(!trigger.Matches(native), "focus listener must be ready");
        generation.Ready = true;
        Check(trigger.Matches(native), "stable focus at shortcut");
        generation.Changed();
        Check(!trigger.Matches(native) && ReadSelection(trigger) == null,
            "delayed worker rejects focus change with the same native window");
        var next = new FocusSnapshot(generation, generation.Current, native);
        Check(next.Matches(native), "new shortcut accepts current generation");
        generation.Changed();
        Check(!next.Matches(native), "focus change before delivery invalidates selection");
        var message = SelectionMessage(new[] { "synthetic", "passage \u0928" });
        var reply = Json.Deserialize<Dictionary<string, string>>(message);
        Check(reply["kind"] == "readSelection" && reply["text"] == "synthetic\npassage \u0928", "selected-text wire protocol");
        Check(SelectionMessage(new[] { " " }) == null && SelectionMessage(new[] { new string('x', MaxSelectionBytes) }) == null
            && SelectionMessage(new[] { new string('\u0928', MaxSelectionBytes / 2) }) == null
            && SelectionMessage(new[] { new string('\\', MaxSelectionBytes / 2) }) == null, "empty, encoded selection, and escaping limits");
        Check(Marshal.SizeOf(typeof(Message)) == 48 && Marshal.SizeOf(typeof(GuiThreadInfo)) == 72, "x64 native layout");
        Emit(new { ok = true, checks = 13 });
    }

    private static void Check(bool value, string name)
    {
        if (!value) throw new InvalidOperationException("Windows actions self-test failed: " + name);
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct Message
    {
        public IntPtr Window;
        public uint Id;
        public IntPtr WParam, LParam;
        public uint Time;
        public int X, Y;
        public uint Private;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct GuiThreadInfo
    {
        public uint Size, Flags;
        public IntPtr Active, Focus, Capture, MenuOwner, MoveSize, Caret;
        public int CaretLeft, CaretTop, CaretRight, CaretBottom;
    }

    [DllImport("user32.dll", SetLastError = true)] private static extern bool RegisterHotKey(IntPtr window, int id, uint modifiers, uint key);
    [DllImport("user32.dll")] private static extern bool UnregisterHotKey(IntPtr window, int id);
    [DllImport("user32.dll", EntryPoint = "PeekMessageW")] private static extern bool PeekMessage(out Message message, IntPtr window, uint min, uint max, uint flags);
    [DllImport("user32.dll")] private static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll")] private static extern bool GetGUIThreadInfo(uint thread, ref GuiThreadInfo info);
    [DllImport("user32.dll")] private static extern bool IsChild(IntPtr parent, IntPtr child);
}
