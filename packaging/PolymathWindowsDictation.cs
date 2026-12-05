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

internal static class PolymathWindowsDictation
{
    private const int HoldMilliseconds = 150;
    private const int MaxRecordingSeconds = 600;
    private const int MaxTranscriptBytes = 64 * 1024;
    private const int MaxTypedCharacters = 4096;
    private const int MaxTranscriptionSeconds = 600;
    private const uint ProcessorSse42 = 38;
    private const uint ProcessorAvx2 = 40;
    private static readonly UTF8Encoding Utf8 = new UTF8Encoding(false, true);
    private static readonly JavaScriptSerializer Json = new JavaScriptSerializer();

    private static int Main(string[] args)
    {
        Console.OutputEncoding = Utf8;
        try
        {
            if (args.Length == 2 && args[0] == "--probe-whisper")
            {
                var sse42 = IsProcessorFeaturePresent(ProcessorSse42);
                var avx2 = IsProcessorFeaturePresent(ProcessorAvx2);
                var custom = Environment.GetEnvironmentVariable("POLYMATH_WHISPER_BIN");
                var selected = SelectWhisper(args[1], custom, sse42, avx2, File.Exists, ProbeWhisperCpu);
                Emit(new { selected, sse42, avx2, explicitOverride = !String.IsNullOrEmpty(custom) });
                return 0;
            }
            if (args.Length == 1 && args[0] == "--self-test-whisper-selection")
            {
                TestWhisperSelection();
                return 0;
            }
            if (args.Length == 1 && args[0] == "--self-test-child")
            {
                Thread.Sleep(30000);
                return 0;
            }
            if (args.Length == 1 && args[0] == "--self-test")
            {
                SelfTest();
                return 0;
            }
            int parentId;
            var chord = args.Length == 3 ? Chord.Parse(args[2]) : null;
            var language = args.Length == 3 ? Language(args[0]) : null;
            if (language == null || chord == null || !int.TryParse(args[1], out parentId) || parentId <= 0)
                throw new ArgumentException("Expected a language, the parent process ID and a Windows dictation shortcut.");
            using (var parent = Process.GetProcessById(parentId))
            {
                var runtime = Runtime.Find();
                // Keep this handle open until process exit so even a forced exit
                // terminates owned descendants before Windows reclaims the job.
                var lifetimeJob = new ProcessJob();
                using (var self = Process.GetCurrentProcess())
                    lifetimeJob.Add(self);
                Run(parent, runtime, chord, language);
                GC.KeepAlive(lifetimeJob);
            }
            return 0;
        }
        catch (Exception error)
        {
            Status(error.Message);
            return 1;
        }
    }

    private static string SelectWhisper(string requested, string custom, bool sse42, bool avx2,
        Func<string, bool> exists, Func<string, bool> probe)
    {
        var baseline = Path.GetFullPath(String.IsNullOrEmpty(custom) ? requested : custom);
        if (!String.IsNullOrEmpty(custom) || !sse42 || !avx2 ||
            !String.Equals(Path.GetFileName(baseline), "whisper-cli.exe", StringComparison.OrdinalIgnoreCase))
            return baseline;
        var directory = Path.GetDirectoryName(baseline);
        var optimized = Path.Combine(directory, "whisper-cli-avx2.exe");
        return exists(optimized) && probe(Path.Combine(directory, "whisper-cpu-probe.exe")) ? optimized : baseline;
    }

    private static bool ProbeWhisperCpu(string path)
    {
        if (!File.Exists(path)) return false;
        try
        {
            using (var process = Process.Start(new ProcessStartInfo(path) {
                UseShellExecute = false, CreateNoWindow = true,
                RedirectStandardOutput = true, RedirectStandardError = true
            }))
            {
                if (process == null) return false;
                if (process.WaitForExit(2000)) return process.ExitCode == 0;
                process.Kill();
            }
        }
        catch (Win32Exception) { }
        catch (InvalidOperationException) { }
        catch (IOException) { }
        return false;
    }

    private static void TestWhisperSelection()
    {
        var baseline = Path.GetFullPath("whisper-cli.exe");
        var optimized = Path.GetFullPath("whisper-cli-avx2.exe");
        var probe = Path.GetFullPath("whisper-cpu-probe.exe");
        var custom = Path.GetFullPath("separate executable.exe");
        Func<string, bool> available = path => path == optimized;
        Func<string, bool> supported = path => path == probe;
        Func<string, bool> unexpected = path => { throw new InvalidOperationException("Unexpected CPU probe."); };
        Check(SelectWhisper(baseline, null, true, true, available, supported) == optimized, "supported CPU selects optimized CLI");
        Check(SelectWhisper(baseline, null, true, true, available, path => false) == baseline, "additional CPU/OS features required");
        Check(SelectWhisper(baseline, null, false, true, available, unexpected) == baseline, "SSE4.2 required");
        Check(SelectWhisper(baseline, null, true, false, available, unexpected) == baseline, "AVX2 required");
        Check(SelectWhisper(baseline, null, true, true, path => false, unexpected) == baseline, "missing optimized CLI");
        Check(SelectWhisper(baseline, baseline, true, true, available, unexpected) == baseline, "explicit baseline stays exact");
        Check(SelectWhisper(baseline, custom, false, false, available, unexpected) == custom, "explicit override stays exact");
        Check(SelectWhisper(custom, null, true, true, available, unexpected) == custom, "custom filename stays exact");
        Emit(new { ok = true, checks = 8 });
    }

    private static string Language(string name)
    {
        var code = name.Split('-')[0];
        return code == "auto" || (code.Length == 2 && code.All(c => c >= 'a' && c <= 'z')) ? code : null;
    }

    private sealed class Chord
    {
        private readonly int[] keys;
        internal readonly string Display;

        private Chord(int first, int second, string display)
        {
            keys = new[] { first, second, 0x20 }; // Space
            Display = display;
        }

        internal static Chord Parse(string value)
        {
            switch (value)
            {
                case "ctrl+shift+space": return new Chord(0x11, 0x10, "Ctrl + Shift + Space");
                case "ctrl+option+space": return new Chord(0x11, 0x12, "Ctrl + Alt + Space");
                case "option+shift+space": return new Chord(0x12, 0x10, "Alt + Shift + Space");
                default: return null;
            }
        }

        internal bool Held(Func<int, bool> down) { return keys.All(down); }
        internal bool Released(Func<int, bool> down) { return !keys.Any(down); }
    }

    private sealed class Request
    {
        internal bool Quit, Cancel;
        internal Chord Shortcut;
        internal string LanguageCode;

        internal static Request Parse(string line)
        {
            if (line.Length > 4096) return null;
            try
            {
                var data = new JavaScriptSerializer().Deserialize<Dictionary<string, object>>(line);
                if (data == null) return null;
                object quit, stop, cancel, language, shortcut;
                return new Request {
                    Quit = data.TryGetValue("quit", out quit) && true.Equals(quit),
                    Cancel = (data.TryGetValue("stop", out stop) && true.Equals(stop))
                          || (data.TryGetValue("cancel", out cancel) && true.Equals(cancel)),
                    LanguageCode = data.TryGetValue("language", out language) && language is string ? Language((string)language) : null,
                    Shortcut = data.TryGetValue("shortcut", out shortcut) && shortcut is string ? Chord.Parse((string)shortcut) : null
                };
            }
            catch (ArgumentException) { return null; }
            catch (InvalidOperationException) { return null; }
        }
    }

    private static void Run(Process parent, Runtime runtime, Chord chord, string language)
    {
        var requests = new ConcurrentQueue<Request>();
        var subscriber = new Thread(() => {
            try
            {
                string line;
                while ((line = Console.ReadLine()) != null)
                {
                    var request = Request.Parse(line);
                    if (request != null) requests.Enqueue(request);
                }
            }
            catch (IOException) { }
            finally { requests.Enqueue(new Request { Quit = true }); }
        });
        subscriber.IsBackground = true;
        subscriber.Start();
        Capture capture = null;
        var armed = false;
        Stopwatch heldSince = null;
        try
        {
            Ready(chord);
            while (!parent.HasExited)
            {
                Request request;
                while (requests.TryDequeue(out request))
                {
                    if (request.Quit) return;
                    if (request.LanguageCode != null) language = request.LanguageCode;
                    if (request.Shortcut != null) chord = request.Shortcut;
                    if (request.Cancel || request.Shortcut != null)
                    {
                        if (capture != null) capture.Dispose();
                        capture = null;
                        armed = false;
                        heldSince = null;
                        Ready(chord);
                    }
                }
                bool held = chord.Held(Down);
                if (!held) { armed = true; heldSince = null; }
                try
                {
                    if (capture != null) capture.ObserveFocus();
                    if (capture != null && capture.Advance(runtime, held))
                    {
                        var text = capture.ReadTranscript();
                        bool inserted = !parent.HasExited && chord.Released(Down) && capture.TryInsert(text);
                        Emit(new { kind = "transcript", text = text, pasted = inserted, copied = false });
                        capture.Dispose();
                        capture = null;
                        Status(inserted ? "Inserted transcript" : "Ready - transcript available for review");
                    }
                    else if (capture == null && armed && held)
                    {
                        if (heldSince == null) heldSince = Stopwatch.StartNew();
                        if (heldSince.ElapsedMilliseconds >= HoldMilliseconds)
                        {
                            armed = false;
                            capture = Capture.Start(runtime, Target.Foreground(), language);
                            Status("Listening locally - release your shortcut to transcribe");
                        }
                    }
                }
                catch (Exception error)
                {
                    if (capture != null) capture.Dispose();
                    capture = null;
                    armed = false;
                    Status(error.Message);
                }
                Thread.Sleep(25);
            }
        }
        finally { if (capture != null) capture.Dispose(); }
    }

    private static bool Down(int key) { return (GetAsyncKeyState(key) & 0x8000) != 0; }
    private static void Emit(object value) { Console.WriteLine(Json.Serialize(value)); }
    private static void Status(string text) { Emit(new { kind = "status", text = text }); }
    private static void Ready(Chord chord) { Status("Ready - hold " + chord.Display + " to dictate"); }

    private sealed class Runtime
    {
        internal readonly string Recorder, Whisper, Model;

        private Runtime(string recorder, string whisper, string model)
        {
            Recorder = recorder;
            Whisper = whisper;
            Model = model;
        }

        internal static string HelperDirectory { get { return Path.GetDirectoryName(typeof(PolymathWindowsDictation).Assembly.Location); } }
        private static string AppDirectory { get { return Environment.GetEnvironmentVariable("POLYMATH_WINDOWS_APP_DIR") ?? HelperDirectory; } }

        internal static string FindRecorder()
        {
            string directory = Environment.GetEnvironmentVariable("POLYMATH_WINDOWS_HELPER_DIR");
            if (!string.IsNullOrEmpty(directory))
            {
                string path = Path.Combine(directory, "PolymathWindowsSpeech.exe");
                if (File.Exists(path)) return Path.GetFullPath(path);
            }
            var besideApp = Path.Combine(AppDirectory, "PolymathWindowsSpeech.exe");
            return File.Exists(besideApp) ? besideApp : Path.Combine(HelperDirectory, "PolymathWindowsSpeech.exe");
        }

        internal static Runtime Find()
        {
            var speech = Path.Combine(AppDirectory, "speech");
            var recorder = FindRecorder();
            var whisper = SelectWhisper(Path.Combine(speech, "whisper-cli.exe"),
                Environment.GetEnvironmentVariable("POLYMATH_WHISPER_BIN"), IsProcessorFeaturePresent(ProcessorSse42),
                IsProcessorFeaturePresent(ProcessorAvx2), File.Exists, ProbeWhisperCpu);
            var model = Path.GetFullPath(Environment.GetEnvironmentVariable("POLYMATH_WHISPER_MODEL") ?? Path.Combine(speech, "models", "ggml-small-q5_1.bin"));
            if (!File.Exists(recorder) || !File.Exists(whisper) || !File.Exists(model))
                throw new IOException("The Windows recorder or local Whisper runtime is missing.");
            return new Runtime(recorder, whisper, model);
        }
    }

    private sealed class Capture : IDisposable
    {
        private readonly Target target;
        private readonly string folder, audio, output, language;
        private Child child;
        private bool recording = true;
        private Stopwatch phase = Stopwatch.StartNew();
        private Stopwatch finishing;
        private bool focusUnchanged = true;

        private Capture(string folder, Target target, string language)
        {
            this.folder = folder;
            this.target = target;
            this.language = language;
            audio = Path.Combine(folder, "audio.wav");
            output = Path.Combine(folder, "transcript");
        }

        internal static Capture Start(Runtime runtime, Target target, string language)
        {
            if (target.Window == IntPtr.Zero) throw new InvalidOperationException("No foreground window for dictation.");
            string root = Environment.GetEnvironmentVariable("POLYMATH_DATA_DIR")
                ?? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Polymath");
            string path = Path.GetFullPath(Path.Combine(root, "dictation", "global-" + Guid.NewGuid().ToString("N")));
            Directory.CreateDirectory(path);
            var capture = new Capture(path, target, language);
            try { capture.child = Child.Start(runtime.Recorder, "--record", capture.audio); }
            catch { capture.Dispose(); throw; }
            return capture;
        }

        internal bool Advance(Runtime runtime, bool held)
        {
            if (child.Process.HasExited)
            {
                int code = child.Process.ExitCode;
                child.Dispose();
                child = null;
                if (code != 0)
                    throw new IOException(recording ? "Windows recording failed. Check microphone access." : "Local Whisper transcription failed.");
                if (!recording) return true;
                var file = new FileInfo(audio);
                if (!file.Exists || file.Length <= 44 || file.Length > 44 + 16000 * 2 * MaxRecordingSeconds)
                    throw new IOException("No bounded microphone recording was produced.");
                child = Child.Start(runtime.Whisper, "-m", runtime.Model, "-f", audio, "-l", language, "-nt", "-np", "-otxt", "-of", output);
                recording = false;
                phase.Restart();
                Status("Transcribing with the local Whisper model...");
            }
            else if (recording && finishing == null && (!held || phase.Elapsed.TotalSeconds >= MaxRecordingSeconds))
            {
                try
                {
                    var input = child.Process.StandardInput;
                    input.BaseStream.WriteByte(10);
                    input.BaseStream.Flush();
                    input.Close();
                }
                catch (IOException) { if (!child.Process.HasExited) throw; }
                finishing = Stopwatch.StartNew();
            }
            else if ((recording && finishing != null && finishing.Elapsed.TotalSeconds > 10)
                || (!recording && phase.Elapsed.TotalSeconds > MaxTranscriptionSeconds))
                throw new IOException("Global dictation timed out.");
            return false;
        }

        internal void ObserveFocus()
        {
            focusUnchanged = focusUnchanged && target.Matches(Target.Foreground());
        }

        internal bool TryInsert(string text) { return focusUnchanged && target.TryType(text); }

        internal string ReadTranscript()
        {
            using (var stream = File.OpenRead(output + ".txt"))
            using (var reader = new BinaryReader(stream))
            {
                var bytes = reader.ReadBytes(MaxTranscriptBytes + 1);
                if (bytes.Length > MaxTranscriptBytes) throw new IOException("The transcript exceeds the 64 KiB limit.");
                var text = Utf8.GetString(bytes).TrimStart('\uFEFF').Trim();
                if (text.Length == 0) throw new IOException("No speech was recognized.");
                return text;
            }
        }

        public void Dispose()
        {
            if (child != null) { child.Dispose(); child = null; }
            DeleteFile(audio);
            DeleteFile(output + ".txt");
            try { Directory.Delete(folder); }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
        }
    }

    private static void DeleteFile(string path)
    {
        try { File.Delete(path); }
        catch (IOException) { }
        catch (UnauthorizedAccessException) { }
    }

    private struct Target
    {
        internal readonly IntPtr Window;
        private readonly uint process;
        private readonly IntPtr focusedWindow;
        private readonly int[] runtimeId;
        private readonly int controlType;

        internal Target(IntPtr window, uint process, IntPtr focusedWindow, int[] runtimeId, int controlType)
        {
            Window = window;
            this.process = process;
            this.focusedWindow = focusedWindow;
            this.runtimeId = runtimeId;
            this.controlType = controlType;
        }

        internal static Target Foreground()
        {
            var native = NativeFocus();
            if (native.focusedWindow == IntPtr.Zero) return native;
            // Accessibility providers are out of process. A blocked provider
            // must not block the recorder's command handling or permit typing.
            var check = Task.Run(() => AutomationFocus(native));
            try { return check.Wait(150) ? check.Result : native; }
            catch (AggregateException) { return native; }
        }

        private static Target NativeFocus()
        {
            var window = GetForegroundWindow();
            uint owner;
            if (window == IntPtr.Zero) return new Target();
            var thread = GetWindowThreadProcessId(window, out owner);
            var info = new GuiThreadInfo { Size = (uint)Marshal.SizeOf(typeof(GuiThreadInfo)) };
            uint focusedOwner;
            var focused = thread != 0 && GetGUIThreadInfo(thread, ref info) && (info.Flags & 0x1e) == 0
                && info.Focus != IntPtr.Zero && (info.Focus == window || IsChild(window, info.Focus))
                && GetWindowThreadProcessId(info.Focus, out focusedOwner) != 0 && focusedOwner == owner
                && GetForegroundWindow() == window ? info.Focus : IntPtr.Zero;
            return new Target(window, owner, focused, null, 0);
        }

        private static Target AutomationFocus(Target native)
        {
            var element = AutomationElement.FocusedElement;
            if (element == null) return native;
            var current = element.Current;
            var type = current.ControlType;
            if (current.ProcessId != native.process || !current.HasKeyboardFocus || !current.IsEnabled
                || current.IsPassword || (type != ControlType.Edit && type != ControlType.Document)) return native;
            var identity = element.GetRuntimeId();
            if (identity == null || identity.Length == 0) return native;
            bool distinctEditWindow = native.Window != native.focusedWindow
                && current.NativeWindowHandle == unchecked((int)native.focusedWindow.ToInt64());
            if (!IsEditable(element, type == ControlType.Edit && distinctEditWindow)) return native;
            var focusedAgain = AutomationElement.FocusedElement;
            var currentIdentity = focusedAgain == null ? null : focusedAgain.GetRuntimeId();
            if (currentIdentity == null || !focusedAgain.Current.HasKeyboardFocus || !identity.SequenceEqual(currentIdentity)) return native;
            if (!native.MatchesNative(NativeFocus())) return native;
            return new Target(native.Window, native.process, native.focusedWindow, identity, type.Id);
        }

        private static bool IsEditable(AutomationElement element, bool allowValuePattern)
        {
            object pattern;
            if (element.TryGetCurrentPattern(ValuePattern.Pattern, out pattern))
            {
                if (((ValuePattern)pattern).Current.IsReadOnly) return false;
                if (allowValuePattern) return true;
            }
            if (!element.TryGetCurrentPattern(TextPattern.Pattern, out pattern)) return false;
            var readOnly = ((TextPattern)pattern).DocumentRange.GetAttributeValue(TextPattern.IsReadOnlyAttribute);
            return readOnly is bool && !(bool)readOnly;
        }

        private bool MatchesNative(Target other)
        {
            return Window != IntPtr.Zero && process != 0 && focusedWindow != IntPtr.Zero
                && Window == other.Window && process == other.process && focusedWindow == other.focusedWindow;
        }

        internal bool Matches(Target other)
        {
            return MatchesNative(other) && runtimeId != null && other.runtimeId != null
                && controlType != 0 && controlType == other.controlType && runtimeId.SequenceEqual(other.runtimeId);
        }

        internal bool TryType(string text)
        {
            if (text.Length > MaxTypedCharacters || !Matches(Foreground())) return false;
            var input = UnicodeInput(text);
            // SendInput targets the current foreground queue. Recheck after
            // building the entire batch and immediately before injecting it.
            return input.Length > 0 && Matches(Foreground())
                && MatchesNative(NativeFocus())
                && SendInput((uint)input.Length, input, Marshal.SizeOf(typeof(Input))) == input.Length;
        }
    }

    private static Input[] UnicodeInput(string text)
    {
        var result = new List<Input>(text.Length * 2);
        foreach (var raw in text)
        {
            char character = raw == '\r' || raw == '\n' || raw == '\t' ? ' ' : raw;
            if (char.IsControl(character)) continue;
            var key = new KeyboardInput { Scan = character, Flags = 4 };
            result.Add(new Input { Type = 1, Payload = new InputUnion { Keyboard = key } });
            key.Flags |= 2; // KEYEVENTF_KEYUP
            result.Add(new Input { Type = 1, Payload = new InputUnion { Keyboard = key } });
        }
        return result.ToArray();
    }

    private sealed class Child : IDisposable
    {
        internal readonly Process Process;
        private readonly ProcessJob job;

        private Child(Process process, ProcessJob job) { Process = process; this.job = job; }

        internal static Child Start(string executable, params string[] args)
        {
            var job = new ProcessJob();
            Process process = null;
            try
            {
                process = Process.Start(new ProcessStartInfo(executable, string.Join(" ", args.Select(Quote))) {
                    UseShellExecute = false, CreateNoWindow = true, RedirectStandardInput = true,
                    RedirectStandardOutput = true, RedirectStandardError = true
                });
                if (!process.HasExited) job.Add(process);
                process.BeginOutputReadLine();
                process.BeginErrorReadLine();
                return new Child(process, job);
            }
            catch
            {
                job.Dispose();
                if (process != null) { if (!process.HasExited) process.Kill(); process.Dispose(); }
                throw;
            }
        }

        public void Dispose()
        {
            job.Dispose();
            Process.WaitForExit(1000);
            Process.Dispose();
        }
    }

    private static string Quote(string arg)
    {
        var result = new StringBuilder().Append('"');
        int backslashes = 0;
        foreach (char character in arg)
        {
            if (character == '\\') { backslashes++; continue; }
            result.Append('\\', character == '"' ? backslashes * 2 + 1 : backslashes);
            result.Append(character);
            backslashes = 0;
        }
        return result.Append('\\', backslashes * 2).Append('"').ToString();
    }

    private sealed class ProcessJob : IDisposable
    {
        private IntPtr handle;

        internal ProcessJob()
        {
            handle = CreateJobObject(IntPtr.Zero, null);
            if (handle == IntPtr.Zero) throw new Win32Exception();
            var limits = new ExtendedJobLimits { Basic = new BasicJobLimits { Flags = 0x2000 } };
            if (!SetInformationJobObject(handle, 9, ref limits, (uint)Marshal.SizeOf(typeof(ExtendedJobLimits))))
            {
                var error = new Win32Exception();
                CloseHandle(handle);
                throw error;
            }
        }

        internal void Add(Process process)
        {
            if (!AssignProcessToJobObject(handle, process.Handle)) throw new Win32Exception();
        }

        public void Dispose()
        {
            var closing = Interlocked.Exchange(ref handle, IntPtr.Zero);
            if (closing != IntPtr.Zero) CloseHandle(closing);
        }
    }

    private static void SelfTest()
    {
        var lifetimeJob = new ProcessJob();
        using (var self = Process.GetCurrentProcess()) lifetimeJob.Add(self);
        var request = Request.Parse("{\"language\":\"en-US\",\"shortcut\":\"ctrl+shift+space\",\"stop\":true}");
        Check(request != null && request.LanguageCode == "en" && request.Cancel && request.Shortcut != null, "line protocol");
        Check(Request.Parse("{\"quit\":true}").Quit && Request.Parse("not JSON") == null, "quit and invalid command");
        Check(Chord.Parse("win+shift+space") == null && request.Shortcut.Held(key => key == 0x11 || key == 0x10 || key == 0x20)
            && !request.Shortcut.Held(key => key != 0x20)
            && request.Shortcut.Released(key => false)
            && !request.Shortcut.Released(key => key == 0x11), "required-key polling contract");
        var window = new IntPtr(1);
        var control = new IntPtr(2);
        var identity = new[] { 42, 7 };
        var target = new Target(window, 10, control, identity, 50004);
        Check(target.Matches(new Target(window, 10, control, new[] { 42, 7 }, 50004))
            && !target.Matches(new Target(window, 11, control, identity, 50004))
            && !target.Matches(new Target(new IntPtr(9), 10, control, identity, 50004))
            && !target.Matches(new Target()), "window and process identity");
        Check(!target.Matches(new Target(window, 10, new IntPtr(3), identity, 50004))
            && !target.Matches(new Target(window, 10, control, new[] { 42, 8 }, 50004))
            && !target.Matches(new Target(window, 10, control, identity, 50030))
            && !target.Matches(new Target(window, 10, control, null, 0)), "same-window focused-control safety");
        var inputs = UnicodeInput("\u0928\ud83d\ude00");
        Check(Marshal.SizeOf(typeof(Input)) == 40 && Marshal.SizeOf(typeof(ExtendedJobLimits)) == 144
            && Marshal.SizeOf(typeof(GuiThreadInfo)) == 72
            && inputs.Length == 6 && inputs[0].Payload.Keyboard.Scan == 0x0928
            && inputs[5].Payload.Keyboard.Flags == 6, "x64 input/job layout and Unicode packets");
        string quoted = Quote("with space\\");
        Check(quoted == "\"with space\\\\\"" && Quote("embedded\"quote") == "\"embedded\\\"quote\"" && Quote("") == "\"\"", "argument quoting");

        var own = typeof(PolymathWindowsDictation).Assembly.Location;
        int childId;
        using (var child = Child.Start(own, "--self-test-child"))
        {
            childId = child.Process.Id;
            Check(!child.Process.HasExited, "disposable child starts");
        }
        bool running = false;
        try { using (var stopped = Process.GetProcessById(childId)) running = !stopped.HasExited; }
        catch (ArgumentException) { }
        Check(!running, "owned job cancellation");

        var wav = Path.Combine(Path.GetTempPath(), "Polymath synthetic " + Guid.NewGuid().ToString("N") + ".wav");
        try
        {
            using (var fixture = Child.Start(Runtime.FindRecorder(), "--self-test-recorder", wav))
                Check(fixture.Process.WaitForExit(5000) && fixture.Process.ExitCode == 0, "synthetic recorder execution");
            var data = File.ReadAllBytes(wav);
            Check(data.Length == 52 && Encoding.ASCII.GetString(data, 0, 4) == "RIFF"
                && BitConverter.ToInt32(data, 24) == 16000 && BitConverter.ToInt32(data, 40) == 8, "synthetic WAV");
        }
        finally { DeleteFile(wav); }
        Emit(new { ok = true, checks = 11 });
        GC.KeepAlive(lifetimeJob);
    }

    private static void Check(bool result, string name)
    {
        if (!result) throw new InvalidOperationException("Self-test failed: " + name);
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct Input { public uint Type; public InputUnion Payload; }
    [StructLayout(LayoutKind.Explicit, Size = 32)]
    private struct InputUnion { [FieldOffset(0)] public KeyboardInput Keyboard; }
    [StructLayout(LayoutKind.Sequential)]
    private struct KeyboardInput { public ushort VirtualKey, Scan; public uint Flags, Time; public UIntPtr Extra; }
    [StructLayout(LayoutKind.Sequential)]
    private struct GuiThreadInfo
    {
        public uint Size, Flags;
        public IntPtr Active, Focus, Capture, MenuOwner, MoveSize, Caret;
        public int CaretLeft, CaretTop, CaretRight, CaretBottom;
    }
    [StructLayout(LayoutKind.Sequential)]
    private struct BasicJobLimits
    {
        public long ProcessTime, JobTime;
        public uint Flags;
        public UIntPtr Minimum, Maximum;
        public uint Active;
        public UIntPtr Affinity;
        public uint Priority, Scheduling;
    }
    [StructLayout(LayoutKind.Sequential)]
    private struct IoCounters { public ulong Read, Write, Other, ReadBytes, WriteBytes, OtherBytes; }
    [StructLayout(LayoutKind.Sequential)]
    private struct ExtendedJobLimits { public BasicJobLimits Basic; public IoCounters Io; public UIntPtr Process, Job, PeakProcess, PeakJob; }

    [DllImport("user32.dll")] private static extern short GetAsyncKeyState(int key);
    [DllImport("user32.dll")] private static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll")] private static extern bool GetGUIThreadInfo(uint threadId, ref GuiThreadInfo info);
    [DllImport("user32.dll")] private static extern bool IsChild(IntPtr parent, IntPtr child);
    [DllImport("user32.dll", SetLastError = true)] private static extern uint SendInput(uint count, Input[] input, int size);
    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)] private static extern IntPtr CreateJobObject(IntPtr attributes, string name);
    [DllImport("kernel32.dll", SetLastError = true)] private static extern bool SetInformationJobObject(IntPtr job, int kind, ref ExtendedJobLimits limits, uint length);
    [DllImport("kernel32.dll", SetLastError = true)] private static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);
    [DllImport("kernel32.dll", SetLastError = true)] private static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool IsProcessorFeaturePresent(uint feature);
}
