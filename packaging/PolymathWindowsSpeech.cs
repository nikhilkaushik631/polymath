using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Speech.Synthesis;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Web.Script.Serialization;
using Microsoft.Win32.SafeHandles;

internal static class PolymathWindowsSpeech
{
    private const int MaxTextBytes = 4 * 1024 * 1024;
    private const uint ProcessorSse42 = 38;
    private const uint ProcessorAvx2 = 40;
    private static readonly UTF8Encoding Utf8 = new UTF8Encoding(false, true);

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
                Console.WriteLine(new JavaScriptSerializer().Serialize(new { selected, sse42, avx2, explicitOverride = !String.IsNullOrEmpty(custom) }));
                return 0;
            }
            if (args.Length == 1 && args[0] == "--self-test-whisper-selection")
            {
                TestWhisperSelection();
                return 0;
            }
            if (args.Length == 1 && args[0] == "--probe-input")
            {
                var count = Recorder.InputCount();
                Console.WriteLine(new JavaScriptSerializer().Serialize(new { available = count > 0, deviceCount = count }));
                return 0;
            }
            if (args.Length == 2 && args[0] == "--record")
            {
                Recorder.Record(args[1]);
                Console.WriteLine("recorded");
                return 0;
            }
            if (args.Length == 2 && args[0] == "--self-test-recorder")
            {
                Recorder.Test(args[1]);
                return 0;
            }
            if (args.Length == 1 && args[0] == "--recover-dictation")
            {
                DictationFiles.Recover();
                return 0;
            }
            if (args.Length == 3 && args[0] == "--record-owned")
            {
                using (var parent = Process.GetProcessById(OwnerId(args[1])))
                    RecordOwned(parent, args[2]);
                Console.WriteLine("recorded");
                return 0;
            }
            if ((args.Length == 7 || args.Length == 9) && args[0] == "--transcribe")
            {
                int timeout = 120;
                if (args.Length == 9 && (args[7] != "--timeout" ||
                    !int.TryParse(args[8], NumberStyles.None, CultureInfo.InvariantCulture, out timeout) || timeout < 1 || timeout > 120))
                    throw new ArgumentException("Dictation timeout must be between 1 and 120 seconds.");
                using (var parent = Process.GetProcessById(OwnerId(args[1])))
                    Transcribe(parent, args[2], args[3], args[4], args[5], args[6], timeout);
                return 0;
            }
            using (var speech = new SpeechSynthesizer())
            {
                if (args.Length == 1 && args[0] == "--voices")
                {
                    var voices = speech.GetInstalledVoices()
                        .Where(voice => voice.Enabled)
                        .Select(voice => new {
                            name = voice.VoiceInfo.Name,
                            language = voice.VoiceInfo.Culture.Name.Replace('-', '_')
                        });
                    Console.WriteLine(new JavaScriptSerializer().Serialize(voices.ToArray()));
                    return 0;
                }
                var options = ReadOptions(args);
                var name = options["--voice"];
                int wordsPerMinute;
                if (!int.TryParse(options["--rate"], NumberStyles.None, CultureInfo.InvariantCulture, out wordsPerMinute)
                    || wordsPerMinute < 140 || wordsPerMinute > 260)
                    throw new ArgumentException("Reading pace must be between 140 and 260 words per minute.");
                if (!speech.GetInstalledVoices().Any(voice => voice.Enabled && voice.VoiceInfo.Name == name))
                    throw new ArgumentException("The selected Windows voice is not installed or enabled.");
                speech.SelectVoice(name);
                if (speech.Voice.Name != name)
                    throw new InvalidOperationException("Windows could not select the requested voice.");
                speech.Rate = (int)Math.Round((wordsPerMinute - 190) / 15.0, MidpointRounding.AwayFromZero);
                var text = ReadText(options["--text-file"]);
                string output;
                if (options.TryGetValue("--output", out output))
                    WriteWave(speech, text, output);
                else
                {
                    speech.SetOutputToDefaultAudioDevice();
                    speech.Speak(text);
                }
            }
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine(error.Message);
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
        if (SelectWhisper(baseline, null, true, true, available, supported) != optimized ||
            SelectWhisper(baseline, null, true, true, available, path => false) != baseline ||
            SelectWhisper(baseline, null, false, true, available, unexpected) != baseline ||
            SelectWhisper(baseline, null, true, false, available, unexpected) != baseline ||
            SelectWhisper(baseline, null, true, true, path => false, unexpected) != baseline ||
            SelectWhisper(baseline, baseline, true, true, available, unexpected) != baseline ||
            SelectWhisper(baseline, custom, false, false, available, unexpected) != custom ||
            SelectWhisper(custom, null, true, true, available, unexpected) != custom)
            throw new InvalidOperationException("Whisper executable selection self-test failed.");
        Console.WriteLine("{\"ok\":true,\"checks\":8}");
    }

    [DllImport("kernel32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool IsProcessorFeaturePresent(uint feature);

    private static int OwnerId(string value)
    {
        int id;
        if (!int.TryParse(value, NumberStyles.None, CultureInfo.InvariantCulture, out id) || id <= 0)
            throw new ArgumentException("Expected the owning Polymath process ID.");
        return id;
    }

    private static void RecordOwned(Process parent, string audio)
    {
        var files = DictationFiles.ForAudio(audio, parent.Id);
        long started = parent.StartTime.ToUniversalTime().Ticks;
        bool recorded = false;
        var marker = files.CreateMarker(started);
        try
        {
            Recorder.Record(files.Audio);
            if (parent.HasExited) throw new IOException("Dictation cancelled because Polymath closed.");
            recorded = true;
        }
        finally
        {
            marker.Dispose();
            if (!recorded) files.Discard();
        }
    }

    private static void Transcribe(Process parent, string whisper, string model, string audio, string output, string language, int timeout)
    {
        var files = DictationFiles.ForAudio(audio, parent.Id);
        if (!String.Equals(Path.GetFullPath(output), files.Output, StringComparison.OrdinalIgnoreCase))
            throw new ArgumentException("Dictation output must belong to the audio job.");
        if (language != "auto" && (language.Length != 2 || language.Any(ch => ch < 'a' || ch > 'z')))
            throw new ArgumentException("Invalid Whisper language code.");
        bool done = false;
        var marker = files.OpenMarker(parent.StartTime.ToUniversalTime().Ticks);
        try
        {
            int cancelled = 0;
            var watch = new Thread(() => {
                try { Console.OpenStandardInput().ReadByte(); }
                catch (IOException) { }
                Volatile.Write(ref cancelled, 1);
            }) { IsBackground = true };
            watch.Start();
            Func<bool> shouldStop = () => Volatile.Read(ref cancelled) != 0 || parent.HasExited;
            if (!DictationFiles.OrdinaryFile(files.Audio) || new FileInfo(files.Audio).Length > Recorder.MaxWaveBytes)
                throw new IOException("The local dictation recording is missing or too large.");
            if (File.Exists(files.Text) || Directory.Exists(files.Text))
                throw new IOException("The dictation job already has transcript output.");
            whisper = SelectWhisper(whisper, Environment.GetEnvironmentVariable("POLYMATH_WHISPER_BIN"),
                IsProcessorFeaturePresent(ProcessorSse42), IsProcessorFeaturePresent(ProcessorAvx2), File.Exists, ProbeWhisperCpu);
            model = Path.GetFullPath(model);
            if (!File.Exists(whisper) || !File.Exists(model)) throw new IOException("The local Whisper runtime is missing.");
            WhisperJob.Run(whisper, new[] { "-m", model, "-f", files.Audio, "-l", language,
                "-nt", "-np", "-otxt", "-of", files.Output }, timeout, shouldStop);
            if (shouldStop()) throw new IOException("Local transcription cancelled.");
            if (File.Exists(files.Text) && (!DictationFiles.OrdinaryFile(files.Text) || new FileInfo(files.Text).Length > MaxTextBytes))
                throw new IOException("Local transcription returned invalid or oversized output.");
            done = true;
        }
        finally
        {
            marker.Dispose();
            // Keep the transcript and journal until the owning app consumes the output.
            if (done) DictationFiles.RemoveFile(files.Audio);
            else files.Discard();
        }
    }

    private sealed class DictationFiles
    {
        private const string MarkerHeader = "polymath-in-app-dictation-v1\n";
        private static readonly Regex JobName = new Regex(@"\Apolymath-dictation-([1-9][0-9]{0,9})-([0-9]{1,20})\z",
            RegexOptions.CultureInvariant);
        private readonly string marker;
        private readonly int parent;
        internal readonly string Audio, Output, Text;

        private DictationFiles(string root, string stem, int parent)
        {
            this.parent = parent;
            string path = Path.Combine(root, stem);
            Audio = path + ".wav";
            Output = path + ".transcript";
            Text = Output + ".txt";
            marker = path + ".job";
        }

        private static string Root()
        {
            string data = Environment.GetEnvironmentVariable("POLYMATH_DATA_DIR");
            if (String.IsNullOrEmpty(data)) data = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Polymath");
            if (data.Replace('/', '\\').StartsWith(@"\\", StringComparison.Ordinal))
                throw new IOException("Dictation requires a local app-data folder.");
            string full = Path.GetFullPath(Path.Combine(data, "dictation"));
            if (full.Length < 3 || full[1] != ':' || full[2] != '\\' || GetDriveType(full.Substring(0, 3)) != 3)
                throw new IOException("Dictation requires a local app-data folder.");
            string current = full.Substring(0, 3);
            foreach (string segment in full.Substring(3).Split('\\'))
            {
                current = Path.Combine(current, segment);
                try
                {
                    if ((File.GetAttributes(current) & FileAttributes.ReparsePoint) != 0)
                        throw new IOException("The recording folder must not use symbolic links or reparse points.");
                }
                catch (FileNotFoundException) { break; }
                catch (DirectoryNotFoundException) { break; }
            }
            return full;
        }

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] private static extern uint GetDriveType(string root);

        private static DictationFiles FromStem(string root, string stem)
        {
            Match match = JobName.Match(stem);
            int parent;
            ulong nonce;
            if (!match.Success || !Int32.TryParse(match.Groups[1].Value, NumberStyles.None, CultureInfo.InvariantCulture, out parent) ||
                !UInt64.TryParse(match.Groups[2].Value, NumberStyles.None, CultureInfo.InvariantCulture, out nonce)) return null;
            return new DictationFiles(root, stem, parent);
        }

        internal static DictationFiles ForAudio(string path, int parent)
        {
            string root = Root();
            path = Path.GetFullPath(path);
            var files = FromStem(root, Path.GetFileNameWithoutExtension(path));
            if (files == null || files.parent != parent || !String.Equals(path, files.Audio, StringComparison.OrdinalIgnoreCase))
                throw new IOException("Recording must belong to the current app's dictation job.");
            return files;
        }

        internal FileStream CreateMarker(long started)
        {
            if (File.Exists(Audio) || File.Exists(Text) || Directory.Exists(Audio) || Directory.Exists(Text))
                throw new IOException("The recording job already exists.");
            var stream = new FileStream(marker, FileMode.CreateNew, FileAccess.Write, FileShare.Read);
            try
            {
                byte[] bytes = Utf8.GetBytes(MarkerHeader + started.ToString(CultureInfo.InvariantCulture));
                stream.Write(bytes, 0, bytes.Length);
                stream.Flush(true);
                return stream;
            }
            catch { stream.Dispose(); RemoveFile(marker); throw; }
        }

        internal FileStream OpenMarker(long started)
        {
            if (!OrdinaryFile(marker)) throw new IOException("The recording's dictation journal is missing.");
            var stream = new FileStream(marker, FileMode.Open, FileAccess.ReadWrite, FileShare.Read);
            try
            {
                if (ReadMarker(stream) != started) throw new IOException("The recording belongs to a different Polymath process.");
                return stream;
            }
            catch { stream.Dispose(); throw; }
        }

        private static long ReadMarker(FileStream stream)
        {
            if (stream.Length == 0 || stream.Length > 128) return 0;
            byte[] bytes = new byte[128];
            int count = stream.Read(bytes, 0, bytes.Length);
            string text = Utf8.GetString(bytes, 0, count);
            long started;
            return text.StartsWith(MarkerHeader, StringComparison.Ordinal) &&
                Int64.TryParse(text.Substring(MarkerHeader.Length), NumberStyles.None, CultureInfo.InvariantCulture, out started) &&
                started > 0 && started <= DateTime.MaxValue.Ticks ? started : 0;
        }

        internal static bool OrdinaryFile(string path)
        {
            return File.Exists(path) && (File.GetAttributes(path) & (FileAttributes.ReparsePoint | FileAttributes.Directory)) == 0;
        }

        internal static bool RemoveFile(string path)
        {
            try
            {
                FileAttributes attributes = File.GetAttributes(path);
                if ((attributes & (FileAttributes.ReparsePoint | FileAttributes.Directory)) != 0) return false;
                File.Delete(path);
                return true;
            }
            catch (FileNotFoundException) { return true; }
            catch (DirectoryNotFoundException) { return true; }
            catch (IOException) { return false; }
            catch (UnauthorizedAccessException) { return false; }
        }

        internal void Discard()
        {
            if (RemoveFile(Audio) & RemoveFile(Text)) RemoveFile(marker);
        }

        internal static void Recover()
        {
            string root = Root();
            if (!Directory.Exists(root)) return;
            foreach (string path in Directory.EnumerateFiles(root, "polymath-dictation-*.job").Take(128))
            {
                var files = FromStem(root, Path.GetFileNameWithoutExtension(path));
                if (files == null) continue;
                try
                {
                    if (!OrdinaryFile(files.marker)) continue;
                    bool cleaned;
                    using (var stream = new FileStream(files.marker, FileMode.Open, FileAccess.ReadWrite, FileShare.None))
                    {
                        long started = ReadMarker(stream);
                        if (started == 0 || OwnerActive(files.parent, started)) continue;
                        cleaned = RemoveFile(files.Audio) & RemoveFile(files.Text);
                    }
                    if (cleaned) RemoveFile(files.marker);
                }
                catch (IOException) { }
                catch (UnauthorizedAccessException) { }
                catch (DecoderFallbackException) { }
            }
        }

        private static bool OwnerActive(int id, long started)
        {
            try
            {
                using (var process = Process.GetProcessById(id))
                    return !process.HasExited && process.StartTime.ToUniversalTime().Ticks == started;
            }
            catch (ArgumentException) { return false; }
            catch (InvalidOperationException) { return true; }
            catch (System.ComponentModel.Win32Exception) { return true; }
        }
    }

    private static class WhisperJob
    {
        private const uint ExtendedStartupInfoPresent = 0x00080000, CreateNoWindow = 0x08000000;
        private const uint JobKillOnClose = 0x2000, WaitTimeout = 258;
        private const int JobListAttribute = 0x2000D, BasicAccounting = 1, ExtendedLimits = 9;

        internal static void Run(string executable, string[] arguments, int timeout, Func<bool> cancelled)
        {
            if (cancelled()) throw new IOException("Local transcription cancelled.");
            using (var job = CreateJobObject(IntPtr.Zero, null))
            {
                Check(!job.IsInvalid, "create the local transcription job");
                var limits = new JobLimits { Basic = new BasicLimits { Flags = JobKillOnClose } };
                Check(SetInformationJobObject(job, ExtendedLimits, ref limits, (uint)Marshal.SizeOf(typeof(JobLimits))), "configure the local transcription job");
                ProcessInfo started = Start(job, executable, arguments);
                using (var process = new SafeFileHandle(started.Process, true))
                using (var thread = new SafeFileHandle(started.Thread, true))
                {
                    Stopwatch clock = Stopwatch.StartNew();
                    try
                    {
                        uint wait;
                        while ((wait = WaitForSingleObject(process, 50)) == WaitTimeout)
                        {
                            if (cancelled()) throw new IOException("Local transcription cancelled.");
                            if (clock.Elapsed.TotalSeconds >= timeout) throw new IOException("Local transcription exceeded its time limit.");
                        }
                        Check(wait == 0, "wait for local Whisper");
                        uint code;
                        Check(GetExitCodeProcess(process, out code), "read the local Whisper status");
                        if (code != 0) throw new IOException("Local Whisper exited with code " + code + ".");
                    }
                    finally
                    {
                        TerminateJobObject(job, 1);
                        WaitForSingleObject(process, 1000);
                        for (int i = 0; i < 40; i++)
                        {
                            JobAccounting accounting;
                            if (!QueryInformationJobObject(job, BasicAccounting, out accounting, (uint)Marshal.SizeOf(typeof(JobAccounting)), IntPtr.Zero)
                                || accounting.ActiveProcesses == 0) break;
                            Thread.Sleep(25);
                        }
                    }
                }
            }
        }

        private static ProcessInfo Start(SafeFileHandle job, string executable, string[] arguments)
        {
            UIntPtr size = UIntPtr.Zero;
            InitializeProcThreadAttributeList(IntPtr.Zero, 1, 0, ref size);
            Check(size != UIntPtr.Zero, "size the local transcription attributes");
            IntPtr list = Marshal.AllocHGlobal(checked((int)size.ToUInt64()));
            IntPtr jobs = IntPtr.Zero;
            bool initialized = false;
            try
            {
                initialized = InitializeProcThreadAttributeList(list, 1, 0, ref size);
                Check(initialized, "initialize the local transcription attributes");
                jobs = Marshal.AllocHGlobal(IntPtr.Size);
                Marshal.WriteIntPtr(jobs, job.DangerousGetHandle());
                Check(UpdateProcThreadAttribute(list, 0, new IntPtr(JobListAttribute), jobs, new UIntPtr((uint)IntPtr.Size),
                    IntPtr.Zero, IntPtr.Zero), "attach the local transcription job");
                var startup = new StartupInfoEx { Attributes = list, Info = new StartupInfo { Size = Marshal.SizeOf(typeof(StartupInfoEx)) } };
                string command = String.Join(" ", new[] { executable }.Concat(arguments).Select(Quote));
                ProcessInfo process;
                Check(CreateProcess(executable, new StringBuilder(command), IntPtr.Zero, IntPtr.Zero, false,
                    ExtendedStartupInfoPresent | CreateNoWindow, IntPtr.Zero, Path.GetDirectoryName(executable), ref startup, out process),
                    "start local Whisper in its job");
                return process;
            }
            finally
            {
                if (initialized) DeleteProcThreadAttributeList(list);
                Marshal.FreeHGlobal(jobs);
                Marshal.FreeHGlobal(list);
            }
        }

        private static string Quote(string arg)
        {
            return "\"" + Regex.Replace(arg, "(\\\\*)(\"|$)", match => match.Groups[1].Value + match.Groups[1].Value +
                (match.Groups[2].Value == "\"" ? "\\\"" : "")) + "\"";
        }

        private static void Check(bool success, string action)
        {
            if (!success) throw new IOException("Could not " + action + " (Windows error " + Marshal.GetLastWin32Error() + ").");
        }

        [StructLayout(LayoutKind.Sequential)] private struct BasicLimits {
            internal long ProcessTime, JobTime;
            internal uint Flags;
            internal UIntPtr MinWorkingSet, MaxWorkingSet;
            internal uint ActiveProcesses;
            internal UIntPtr Affinity;
            internal uint PriorityClass, SchedulingClass;
        }
        [StructLayout(LayoutKind.Sequential)] private struct JobLimits {
            internal BasicLimits Basic;
            internal ulong ReadOps, WriteOps, OtherOps, ReadBytes, WriteBytes, OtherBytes;
            internal UIntPtr ProcessMemory, JobMemory, PeakProcessMemory, PeakJobMemory;
        }
        [StructLayout(LayoutKind.Sequential)] private struct JobAccounting {
            internal long UserTime, KernelTime, PeriodUserTime, PeriodKernelTime;
            internal uint PageFaults, TotalProcesses, ActiveProcesses, TerminatedProcesses;
        }
        [StructLayout(LayoutKind.Sequential)] private struct StartupInfo {
            internal int Size;
            internal IntPtr Reserved, Desktop, Title;
            internal uint X, Y, XSize, YSize, XCount, YCount, Fill, Flags;
            internal ushort ShowWindow, Reserved2;
            internal IntPtr ReservedPointer, Input, Output, Error;
        }
        [StructLayout(LayoutKind.Sequential)] private struct StartupInfoEx {
            internal StartupInfo Info;
            internal IntPtr Attributes;
        }
        [StructLayout(LayoutKind.Sequential)] private struct ProcessInfo {
            internal IntPtr Process, Thread;
            internal uint ProcessId, ThreadId;
        }

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] private static extern SafeFileHandle CreateJobObject(IntPtr attributes, string name);
        [DllImport("kernel32.dll", SetLastError = true)] private static extern bool SetInformationJobObject(SafeFileHandle job, int kind, ref JobLimits info, uint length);
        [DllImport("kernel32.dll", SetLastError = true)] private static extern bool QueryInformationJobObject(SafeFileHandle job, int kind, out JobAccounting info, uint length, IntPtr returned);
        [DllImport("kernel32.dll", SetLastError = true)] private static extern bool TerminateJobObject(SafeFileHandle job, uint exitCode);
        [DllImport("kernel32.dll", SetLastError = true)] private static extern bool InitializeProcThreadAttributeList(IntPtr list, int count, uint flags, ref UIntPtr size);
        [DllImport("kernel32.dll", SetLastError = true)] private static extern bool UpdateProcThreadAttribute(IntPtr list, uint flags, IntPtr attribute, IntPtr value, UIntPtr size, IntPtr previous, IntPtr returned);
        [DllImport("kernel32.dll")] private static extern void DeleteProcThreadAttributeList(IntPtr list);
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] private static extern bool CreateProcess(string executable, StringBuilder command,
            IntPtr processAttributes, IntPtr threadAttributes, bool inherit, uint flags, IntPtr environment, string directory, ref StartupInfoEx startup, out ProcessInfo result);
        [DllImport("kernel32.dll", SetLastError = true)] private static extern uint WaitForSingleObject(SafeFileHandle handle, uint milliseconds);
        [DllImport("kernel32.dll", SetLastError = true)] private static extern bool GetExitCodeProcess(SafeFileHandle handle, out uint code);
    }

    private static Dictionary<string, string> ReadOptions(string[] args)
    {
        var options = new Dictionary<string, string>(StringComparer.Ordinal);
        if (args.Length == 0 || args[0] != "--speak" || args.Length % 2 == 0)
            throw new ArgumentException("Use --voices, --speak --voice NAME --rate WPM --text-file PATH [--output WAV], --probe-input, or --record WAV.");
        for (int index = 1; index < args.Length; index += 2)
        {
            var flag = args[index];
            if (flag != "--voice" && flag != "--rate" && flag != "--text-file" && flag != "--output")
                throw new ArgumentException("Unknown speech option: " + flag);
            if (options.ContainsKey(flag) || string.IsNullOrWhiteSpace(args[index + 1]))
                throw new ArgumentException("Expected one value for " + flag + ".");
            options.Add(flag, args[index + 1]);
        }
        if (!options.ContainsKey("--voice") || !options.ContainsKey("--rate") || !options.ContainsKey("--text-file"))
            throw new ArgumentException("Speech requires a voice, reading pace and text file.");
        return options;
    }

    private static string ReadText(string path)
    {
        using (var stream = File.OpenRead(path))
        using (var reader = new BinaryReader(stream))
        {
            var bytes = reader.ReadBytes(MaxTextBytes + 1);
            if (bytes.Length > MaxTextBytes)
                throw new ArgumentException("The passage exceeds the 4 MiB narration limit.");
            var text = Utf8.GetString(bytes).TrimStart('\uFEFF');
            if (string.IsNullOrWhiteSpace(text))
                throw new ArgumentException("Select text to read aloud.");
            return text;
        }
    }

    private static void WriteWave(SpeechSynthesizer speech, string text, string output)
    {
        var stream = new FileStream(output, FileMode.CreateNew, FileAccess.ReadWrite, FileShare.None);
        try
        {
            using (stream)
            {
                speech.SetOutputToWaveStream(stream);
                try { speech.Speak(text); }
                finally { speech.SetOutputToNull(); }
            }
        }
        catch
        {
            File.Delete(output);
            throw;
        }
    }

    private static class Recorder
    {
        private const int SamplesPerSecond = 16000;
        private const int SampleBytes = 2;
        private const int MaxSeconds = 10 * 60;
        private const int MaxBytes = SamplesPerSecond * SampleBytes * MaxSeconds;
        internal const int MaxWaveBytes = MaxBytes + 44;
        private const int BufferBytes = SamplesPerSecond * SampleBytes / 10;
        private const uint DefaultDevice = uint.MaxValue;
        private const uint HeaderDone = 0x00000001;
        private const int StopRequested = 1;
        private const int InputClosed = 2;

        internal static uint InputCount()
        {
            return waveInGetNumDevs();
        }

        internal static void Record(string path)
        {
            WriteRecording(path, MaxBytes, Capture);
        }

        internal static void Test(string path)
        {
            if (Marshal.SizeOf(typeof(WaveFormat)) != 18 || Marshal.SizeOf(typeof(WaveHeader)) != 48)
                throw new InvalidOperationException("Unexpected x64 audio buffer layout.");
            if (ReadStopRequest(new StringReader("\n")) != StopRequested
                || ReadStopRequest(new StringReader("\r\n")) != StopRequested
                || ReadStopRequest(new StringReader("")) != InputClosed)
                throw new InvalidOperationException("Unexpected recording stop or EOF handling.");
            WriteRecording(path, 8, wave => {
                var samples = new byte[] { 0, 0, 255, 127, 0, 128 };
                wave.Append(samples, samples.Length);
                wave.Append(samples, samples.Length);
                wave.Append(samples, samples.Length);
                if (!wave.Full)
                    throw new InvalidOperationException("Synthetic recording did not reach its output limit.");
            });
        }

        private static void WriteRecording(string path, int limit, Action<PcmWave> capture)
        {
            if (!Path.IsPathRooted(path) || !string.Equals(Path.GetExtension(path), ".wav", StringComparison.OrdinalIgnoreCase))
                throw new ArgumentException("Recording requires an absolute .wav output path.");
            var stream = new FileStream(path, FileMode.CreateNew, FileAccess.ReadWrite, FileShare.None);
            try
            {
                using (stream)
                using (var writer = new BinaryWriter(stream))
                {
                    var wave = new PcmWave(writer, limit);
                    capture(wave);
                    wave.Finish();
                }
            }
            catch
            {
                File.Delete(path);
                throw;
            }
        }

        private static void Capture(PcmWave wave)
        {
            var format = new WaveFormat {
                FormatTag = 1, Channels = 1, SamplesPerSec = SamplesPerSecond,
                AvgBytesPerSec = SamplesPerSecond * SampleBytes, BlockAlign = SampleBytes,
                BitsPerSample = SampleBytes * 8
            };
            IntPtr device;
            Check(waveInOpen(out device, DefaultDevice, ref format, IntPtr.Zero, IntPtr.Zero, 0),
                "open the microphone. Check microphone access in Windows Settings");
            var buffers = new InputBuffer[3];
            try
            {
                for (int index = 0; index < buffers.Length; index++)
                {
                    var buffer = new InputBuffer();
                    buffers[index] = buffer;
                    buffer.Prepare(device);
                    buffer.Queue(device);
                }
                int stop = 0;
                var listener = new Thread(() => Volatile.Write(ref stop, ReadStopRequest(Console.In)));
                listener.IsBackground = true;
                listener.Start();
                Check(waveInStart(device), "start microphone recording");
                var timer = Stopwatch.StartNew();
                var data = new byte[BufferBytes];
                int next = 0;
                while (Volatile.Read(ref stop) == 0 && !wave.Full && timer.Elapsed.TotalSeconds < MaxSeconds)
                {
                    if (buffers[next].ReadInto(wave, data))
                    {
                        buffers[next].Queue(device);
                        next = (next + 1) % buffers.Length;
                    }
                    else
                        Thread.Sleep(20);
                }
                Check(waveInReset(device), "stop microphone recording");
                if (Volatile.Read(ref stop) == InputClosed)
                    throw new IOException("Recording cancelled because the app closed its input.");
                for (int count = 0; count < buffers.Length && !wave.Full; count++)
                    buffers[(next + count) % buffers.Length].ReadInto(wave, data);
            }
            finally
            {
                waveInReset(device);
                foreach (var buffer in buffers)
                    if (buffer != null)
                        buffer.Release(device);
                waveInClose(device);
            }
        }

        private static int ReadStopRequest(TextReader input)
        {
            try
            {
                int character;
                do { character = input.Read(); } while (character == '\r');
                return character == '\n' ? StopRequested : InputClosed;
            }
            catch (IOException)
            {
                return InputClosed;
            }
        }

        private static void Check(uint result, string operation)
        {
            if (result != 0)
                throw new IOException(string.Format("Could not {0} (Windows audio error {1}).", operation, result));
        }

        private sealed class PcmWave
        {
            private readonly BinaryWriter writer;
            private readonly int limit;
            private int size;

            internal PcmWave(BinaryWriter writer, int limit)
            {
                this.writer = writer;
                this.limit = limit;
                writer.Write(new byte[44]);
            }

            internal bool Full { get { return size == limit; } }

            internal void Append(byte[] bytes, int count)
            {
                int take = Math.Min(count, limit - size);
                take -= take % SampleBytes;
                writer.Write(bytes, 0, take);
                size += take;
            }

            internal void Finish()
            {
                if (size == 0)
                    throw new IOException("No audio was recorded.");
                writer.BaseStream.Position = 0;
                writer.Write(Encoding.ASCII.GetBytes("RIFF"));
                writer.Write(36 + size);
                writer.Write(Encoding.ASCII.GetBytes("WAVEfmt "));
                writer.Write(16);
                writer.Write((ushort)1);
                writer.Write((ushort)1);
                writer.Write(SamplesPerSecond);
                writer.Write(SamplesPerSecond * SampleBytes);
                writer.Write((ushort)SampleBytes);
                writer.Write((ushort)(8 * SampleBytes));
                writer.Write(Encoding.ASCII.GetBytes("data"));
                writer.Write(size);
                writer.Flush();
            }
        }

        private sealed class InputBuffer
        {
            private static readonly uint HeaderSize = (uint)Marshal.SizeOf(typeof(WaveHeader));
            private readonly IntPtr header;
            private readonly IntPtr data;
            private bool prepared;

            internal InputBuffer()
            {
                data = Marshal.AllocHGlobal(BufferBytes);
                try
                {
                    header = Marshal.AllocHGlobal((int)HeaderSize);
                    Marshal.StructureToPtr(new WaveHeader { Data = data, BufferLength = BufferBytes }, header, false);
                }
                catch
                {
                    if (header != IntPtr.Zero)
                        Marshal.FreeHGlobal(header);
                    Marshal.FreeHGlobal(data);
                    throw;
                }
            }

            internal void Prepare(IntPtr device)
            {
                Check(waveInPrepareHeader(device, header, HeaderSize), "prepare microphone input");
                prepared = true;
            }

            internal void Queue(IntPtr device)
            {
                Check(waveInAddBuffer(device, header, HeaderSize), "queue microphone input");
            }

            internal bool ReadInto(PcmWave wave, byte[] bytes)
            {
                var status = (WaveHeader)Marshal.PtrToStructure(header, typeof(WaveHeader));
                if ((status.Flags & HeaderDone) == 0)
                    return false;
                if (status.RecordedBytes > BufferBytes)
                    throw new IOException("Windows returned an invalid microphone buffer length.");
                int count = (int)status.RecordedBytes;
                Marshal.Copy(data, bytes, 0, count);
                wave.Append(bytes, count);
                return true;
            }

            internal void Release(IntPtr device)
            {
                // If the driver still owns a buffer, let process exit reclaim it.
                if (prepared && waveInUnprepareHeader(device, header, HeaderSize) != 0)
                    return;
                Marshal.FreeHGlobal(header);
                Marshal.FreeHGlobal(data);
            }
        }

        [StructLayout(LayoutKind.Sequential, Pack = 2)]
        private struct WaveFormat
        {
            public ushort FormatTag, Channels;
            public uint SamplesPerSec, AvgBytesPerSec;
            public ushort BlockAlign, BitsPerSample, ExtraSize;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct WaveHeader
        {
            public IntPtr Data;
            public uint BufferLength, RecordedBytes;
            public UIntPtr User;
            public uint Flags, Loops;
            public IntPtr Next;
            public UIntPtr Reserved;
        }

        [DllImport("winmm.dll")] private static extern uint waveInGetNumDevs();
        [DllImport("winmm.dll")] private static extern uint waveInOpen(out IntPtr handle, uint device, ref WaveFormat format, IntPtr callback, IntPtr instance, uint flags);
        [DllImport("winmm.dll")] private static extern uint waveInPrepareHeader(IntPtr device, IntPtr header, uint size);
        [DllImport("winmm.dll")] private static extern uint waveInAddBuffer(IntPtr device, IntPtr header, uint size);
        [DllImport("winmm.dll")] private static extern uint waveInStart(IntPtr device);
        [DllImport("winmm.dll")] private static extern uint waveInReset(IntPtr device);
        [DllImport("winmm.dll")] private static extern uint waveInUnprepareHeader(IntPtr device, IntPtr header, uint size);
        [DllImport("winmm.dll")] private static extern uint waveInClose(IntPtr device);
    }
}
