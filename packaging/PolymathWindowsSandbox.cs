// SPDX-License-Identifier: MIT OR Apache-2.0
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net;
using System.Net.Sockets;
using System.Runtime.InteropServices;
using System.Security.AccessControl;
using System.Security.Cryptography;
using System.Security.Principal;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using Microsoft.Win32.SafeHandles;

internal static class Win32
{
    [StructLayout(LayoutKind.Sequential)] internal struct SecurityCapabilities {
        internal IntPtr AppContainerSid, Capabilities;
        internal uint Count, Reserved;
    }
    [StructLayout(LayoutKind.Sequential)] internal struct StartupInfo {
        internal int Size;
        internal IntPtr Reserved, Desktop, Title;
        internal uint X, Y, XSize, YSize, XCount, YCount, Fill, Flags;
        internal ushort ShowWindow, Reserved2;
        internal IntPtr ReservedPointer, Input, Output, Error;
    }
    [StructLayout(LayoutKind.Sequential)] internal struct StartupInfoEx {
        internal StartupInfo StartupInfo;
        internal IntPtr Attributes;
    }
    [StructLayout(LayoutKind.Sequential)] internal struct ProcessInformation {
        internal IntPtr Process, Thread;
        internal uint ProcessId, ThreadId;
    }
    [StructLayout(LayoutKind.Sequential)] internal struct SecurityAttributes {
        internal int Length;
        internal IntPtr Descriptor;
        internal int Inherit;
    }
    [StructLayout(LayoutKind.Sequential)] internal struct BasicJobLimits {
        internal long ProcessTime, JobTime;
        internal uint Flags;
        internal UIntPtr MinWorkingSet, MaxWorkingSet;
        internal uint ActiveProcesses;
        internal UIntPtr Affinity;
        internal uint PriorityClass, SchedulingClass;
    }
    [StructLayout(LayoutKind.Sequential)] internal struct ExtendedJobLimits {
        internal BasicJobLimits Basic;
        internal ulong ReadOps, WriteOps, OtherOps, ReadBytes, WriteBytes, OtherBytes;
        internal UIntPtr ProcessMemory, JobMemory, PeakProcessMemory, PeakJobMemory;
    }
    [StructLayout(LayoutKind.Sequential)] internal struct FileInformation {
        internal uint Attributes, CreatedLow, CreatedHigh, AccessLow, AccessHigh, WriteLow, WriteHigh, Volume;
        internal uint SizeHigh, SizeLow, LinkCount, FileIndexHigh, FileIndexLow;
    }

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] internal static extern SafeFileHandle CreateJobObject(IntPtr attributes, string name);
    [DllImport("kernel32.dll", SetLastError = true)] internal static extern bool SetInformationJobObject(SafeFileHandle job, int infoClass, ref ExtendedJobLimits limits, uint length);
    [DllImport("kernel32.dll", SetLastError = true)] internal static extern bool TerminateJobObject(SafeFileHandle job, uint exitCode);
    [DllImport("kernel32.dll", SetLastError = true)] internal static extern bool InitializeProcThreadAttributeList(IntPtr list, int count, uint flags, ref UIntPtr size);
    [DllImport("kernel32.dll", SetLastError = true)] internal static extern bool UpdateProcThreadAttribute(IntPtr list, uint flags, IntPtr attribute, IntPtr value, UIntPtr size, IntPtr previous, IntPtr returned);
    [DllImport("kernel32.dll")] internal static extern void DeleteProcThreadAttributeList(IntPtr list);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] internal static extern bool CreateProcess(string application, StringBuilder commandLine,
        IntPtr processAttributes, IntPtr threadAttributes, bool inherit, uint flags, IntPtr environment, string workingDirectory,
        ref StartupInfoEx startup, out ProcessInformation result);
    [DllImport("kernel32.dll", SetLastError = true)] internal static extern bool CreatePipe(out SafeFileHandle read, out SafeFileHandle write, ref SecurityAttributes attributes, uint size);
    [DllImport("kernel32.dll", SetLastError = true)] internal static extern bool SetHandleInformation(SafeFileHandle handle, uint mask, uint flags);
    [DllImport("kernel32.dll", SetLastError = true)] internal static extern uint ResumeThread(SafeFileHandle thread);
    [DllImport("kernel32.dll", SetLastError = true)] internal static extern uint WaitForSingleObject(SafeFileHandle handle, uint milliseconds);
    [DllImport("kernel32.dll", SetLastError = true)] internal static extern bool GetExitCodeProcess(SafeFileHandle handle, out uint exitCode);
    [DllImport("kernel32.dll", SetLastError = true)] internal static extern bool GetFileInformationByHandle(SafeFileHandle file, out FileInformation info);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] internal static extern uint GetFinalPathNameByHandle(SafeFileHandle file, StringBuilder path, uint size, uint flags);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] internal static extern uint GetFullPathName(string path, uint size, StringBuilder full, IntPtr filename);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] internal static extern uint GetDriveType(string root);
    [DllImport("kernel32.dll")] internal static extern IntPtr LocalFree(IntPtr memory);
    [DllImport("advapi32.dll")] internal static extern IntPtr FreeSid(IntPtr sid);
    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, SetLastError = true)] internal static extern bool ConvertStringSecurityDescriptorToSecurityDescriptor(
        string text, uint revision, out IntPtr descriptor, IntPtr size);
    [DllImport("advapi32.dll", SetLastError = true)] internal static extern bool GetSecurityDescriptorSacl(IntPtr descriptor, out bool present, out IntPtr sacl, out bool defaulted);
    [DllImport("advapi32.dll", CharSet = CharSet.Unicode)] internal static extern uint SetNamedSecurityInfo(
        string path, int type, uint info, IntPtr owner, IntPtr group, IntPtr dacl, IntPtr sacl);
    [DllImport("userenv.dll", CharSet = CharSet.Unicode)] internal static extern int CreateAppContainerProfile(string name, string displayName,
        string description, IntPtr capabilities, uint count, out IntPtr appContainerSid);
    [DllImport("userenv.dll", CharSet = CharSet.Unicode)] internal static extern int DeleteAppContainerProfile(string name);

    internal static void Check(bool success, string operation)
    {
        if (!success) throw new IOException(operation + " failed (Windows error " + Marshal.GetLastWin32Error() + ").");
    }
}

internal sealed class AppContainerProfile : IDisposable
{
    private readonly string name;
    internal IntPtr Pointer { get; private set; }
    internal SecurityIdentifier Sid { get { return new SecurityIdentifier(Pointer); } }

    internal AppContainerProfile(string name)
    {
        this.name = name;
        IntPtr sid;
        int result = Win32.CreateAppContainerProfile(name, "Polymath LaTeX", "Temporary local compiler", IntPtr.Zero, 0, out sid);
        if (result != 0) throw new IOException("Could not create the LaTeX AppContainer (Windows error 0x" + result.ToString("X8") + ").");
        Pointer = sid;
    }

    public void Dispose()
    {
        Win32.FreeSid(Pointer);
        int result = Win32.DeleteAppContainerProfile(name);
        if (result != 0) Console.Error.WriteLine("Could not remove the temporary LaTeX profile (Windows error 0x" + result.ToString("X8") + ").");
    }
}

internal sealed class ProcessAttributes : IDisposable
{
    private readonly List<IntPtr> values = new List<IntPtr>();
    internal IntPtr Pointer { get; private set; }

    internal ProcessAttributes(int count)
    {
        UIntPtr size = UIntPtr.Zero;
        Win32.InitializeProcThreadAttributeList(IntPtr.Zero, count, 0, ref size);
        if (size == UIntPtr.Zero) throw new IOException("Windows could not size the sandbox process attributes.");
        Pointer = Marshal.AllocHGlobal(checked((int)size.ToUInt64()));
        if (!Win32.InitializeProcThreadAttributeList(Pointer, count, 0, ref size))
        {
            Marshal.FreeHGlobal(Pointer);
            Win32.Check(false, "Initializing sandbox process attributes");
        }
    }

    internal void Add<T>(int attribute, T value) where T : struct
    {
        int size = Marshal.SizeOf(typeof(T));
        IntPtr pointer = Marshal.AllocHGlobal(size);
        values.Add(pointer);
        Marshal.StructureToPtr(value, pointer, false);
        Win32.Check(Win32.UpdateProcThreadAttribute(Pointer, 0, new IntPtr(attribute), pointer, new UIntPtr((uint)size),
            IntPtr.Zero, IntPtr.Zero), "Setting sandbox process attribute " + attribute.ToString("X"));
    }

    public void Dispose()
    {
        Win32.DeleteProcThreadAttributeList(Pointer);
        foreach (IntPtr value in values) Marshal.FreeHGlobal(value);
        Marshal.FreeHGlobal(Pointer);
    }
}

internal static class SandboxProcess
{
    private const int MaxLog = 1024 * 1024;
    private const uint StartSuspended = 0x4, UnicodeEnvironment = 0x400, ExtendedStartupInfo = 0x80000, NoWindow = 0x08000000;
    private const uint KillOnClose = 0x2000, ActiveLimit = 0x8, ProcessMemoryLimit = 0x100, JobMemoryLimit = 0x200;
    private const int JobList = 0x2000D, SecurityCapabilities = 0x20009, HandleList = 0x20002;

    [StructLayout(LayoutKind.Sequential)] private struct StandardHandles { internal IntPtr Input, Output; }

    internal static int Run(AppContainerProfile profile, string executable, string[] arguments, JobLayout layout,
        int timeout, Func<bool> cancelled, Stream log)
    {
        using (var job = Win32.CreateJobObject(IntPtr.Zero, null))
        using (var attributes = new ProcessAttributes(3))
        {
            Win32.Check(!job.IsInvalid, "Creating the LaTeX process job");
            var limits = new Win32.ExtendedJobLimits {
                Basic = new Win32.BasicJobLimits { Flags = KillOnClose | ActiveLimit | ProcessMemoryLimit | JobMemoryLimit, ActiveProcesses = 8 },
                ProcessMemory = new UIntPtr(768 * 1024 * 1024), JobMemory = new UIntPtr(1024 * 1024 * 1024)
            };
            Win32.Check(Win32.SetInformationJobObject(job, 9, ref limits, (uint)Marshal.SizeOf(typeof(Win32.ExtendedJobLimits))), "Setting LaTeX job limits");
            attributes.Add(JobList, job.DangerousGetHandle());
            attributes.Add(SecurityCapabilities, new Win32.SecurityCapabilities { AppContainerSid = profile.Pointer });

            SafeFileHandle outputRead, outputWrite, inputRead, inputWrite;
            var pipeSecurity = new Win32.SecurityAttributes { Length = Marshal.SizeOf(typeof(Win32.SecurityAttributes)), Inherit = 1 };
            Win32.Check(Win32.CreatePipe(out outputRead, out outputWrite, ref pipeSecurity, 0), "Creating the LaTeX diagnostic pipe");
            using (outputRead)
            using (outputWrite)
            {
                Win32.Check(Win32.CreatePipe(out inputRead, out inputWrite, ref pipeSecurity, 0), "Creating the LaTeX input pipe");
                inputWrite.Dispose(); // The compiler receives EOF on its stdin.
                using (inputRead)
                {
                    Win32.Check(Win32.SetHandleInformation(outputRead, 1, 0), "Protecting the LaTeX diagnostic reader");
                    return Start(executable, arguments, layout, timeout, cancelled, log, job, attributes, inputRead, outputRead, outputWrite);
                }
            }
        }
    }

    private static int Start(string executable, string[] arguments, JobLayout layout, int timeout, Func<bool> cancelled, Stream log,
        SafeFileHandle job, ProcessAttributes attributes, SafeFileHandle input, SafeFileHandle diagnostics, SafeFileHandle writer)
    {
        attributes.Add(HandleList, new StandardHandles { Input = input.DangerousGetHandle(), Output = writer.DangerousGetHandle() });
        var startup = new Win32.StartupInfoEx {
            Attributes = attributes.Pointer,
            StartupInfo = new Win32.StartupInfo {
                Size = Marshal.SizeOf(typeof(Win32.StartupInfoEx)), Flags = 0x100,
                Input = input.DangerousGetHandle(), Output = writer.DangerousGetHandle(), Error = writer.DangerousGetHandle()
            }
        };
        IntPtr environment = Marshal.StringToHGlobalUni(layout.EnvironmentBlock());
        Win32.ProcessInformation process;
        try
        {
            string command = String.Join(" ", new[] { executable }.Concat(arguments).Select(Quote));
            Win32.Check(Win32.CreateProcess(executable, new StringBuilder(command), IntPtr.Zero, IntPtr.Zero, true,
                StartSuspended | UnicodeEnvironment | ExtendedStartupInfo | NoWindow, environment, layout.Source, ref startup, out process),
                "Launching LaTeX in its AppContainer");
        }
        finally { Marshal.FreeHGlobal(environment); }

        writer.Dispose();
        using (var child = new SafeFileHandle(process.Process, true))
        using (var thread = new SafeFileHandle(process.Thread, true))
        {
            int tooMuchLog = 0;
            var relay = new Thread(() => {
                try
                {
                    using (var source = new FileStream(diagnostics, FileAccess.Read))
                    {
                        var buffer = new byte[16384];
                        int total = 0, read;
                        while ((read = source.Read(buffer, 0, buffer.Length)) > 0)
                        {
                            if (total + read > MaxLog) { Interlocked.Exchange(ref tooMuchLog, 1); break; }
                            log.Write(buffer, 0, read);
                            log.Flush();
                            total += read;
                        }
                    }
                }
                catch (IOException) { Interlocked.Exchange(ref tooMuchLog, 1); }
            }) { IsBackground = true };
            relay.Start();
            Stopwatch clock = Stopwatch.StartNew();
            uint code = 1;
            try
            {
                Win32.Check(Win32.ResumeThread(thread) != UInt32.MaxValue, "Resuming the isolated LaTeX process");
                while (true)
                {
                    uint wait = Win32.WaitForSingleObject(child, 50);
                    if (wait == 0) break;
                    Win32.Check(wait == 258, "Waiting for the isolated LaTeX process");
                    if (cancelled()) throw new IOException("LaTeX compilation cancelled.");
                    if (clock.Elapsed.TotalSeconds >= timeout) throw new IOException("LaTeX compilation exceeded its time limit.");
                    if (Volatile.Read(ref tooMuchLog) != 0) throw new IOException("LaTeX compiler output exceeded its limit.");
                }
                Win32.Check(Win32.GetExitCodeProcess(child, out code), "Reading the LaTeX exit status");
            }
            finally
            {
                Win32.TerminateJobObject(job, 1);
                Win32.WaitForSingleObject(child, 1000);
                relay.Join(1000);
            }
            if (Volatile.Read(ref tooMuchLog) != 0) throw new IOException("LaTeX compiler output exceeded its limit.");
            return code == 0 ? 0 : 1;
        }
    }

    internal static string Quote(string arg)
    {
        // Windows CRT arguments double backslashes immediately before quotes or the final delimiter.
        return "\"" + Regex.Replace(arg, "(\\\\*)(\"|$)", m => m.Groups[1].Value + m.Groups[1].Value +
            (m.Groups[2].Value == "\"" ? "\\\"" : "")) + "\"";
    }
}

internal static class LocalPath
{
    private const uint FixedDrive = 3;
    private static readonly char[] InvalidName = Path.GetInvalidFileNameChars();
    private static readonly Regex DeviceName = new Regex(@"\A(?:CON|PRN|AUX|NUL|CONIN\$|CONOUT\$|(?:COM|LPT)[1-9¹²³])\z",
        RegexOptions.CultureInvariant | RegexOptions.IgnoreCase);

    internal static bool IsDeviceName(string name) { return DeviceName.IsMatch(name.Split('.')[0].TrimEnd()); }

    private static bool IsDrivePath(string value)
    {
        return value.Length >= 3 && ((value[0] >= 'A' && value[0] <= 'Z') || (value[0] >= 'a' && value[0] <= 'z')) &&
            value[1] == ':' && value[2] == '\\';
    }

    internal static string Full(string value, Func<string, uint> driveType = null)
    {
        if (String.IsNullOrWhiteSpace(value)) throw new IOException("LaTeX requires a local fixed drive path.");
        string raw = value.Replace('/', '\\');
        if (raw.StartsWith(@"\\", StringComparison.Ordinal))
        {
            if (!value.StartsWith(@"\\?\", StringComparison.Ordinal) || value.IndexOf('/') >= 0 || !IsDrivePath(value.Substring(4)))
                throw new IOException("LaTeX requires a local fixed drive path.");
            raw = value.Substring(4);
        }

        // This normalizes the path lexically. It does not open it or resolve aliases.
        var buffer = new StringBuilder(32768);
        uint size = Win32.GetFullPathName(raw, (uint)buffer.Capacity, buffer, IntPtr.Zero);
        if (size == 0 || size >= buffer.Capacity) throw new IOException("Invalid Windows LaTeX path.");
        string path = buffer.ToString();
        if (!IsDrivePath(path) || path.Substring(3).Split('\\').Any(part => part.IndexOfAny(InvalidName) >= 0 || IsDeviceName(part)))
            throw new IOException("LaTeX requires an ordinary local drive path.");
        string root = path.Substring(0, 3);
        if ((driveType ?? Win32.GetDriveType)(root) != FixedDrive)
            throw new IOException("LaTeX requires a local fixed drive. Network and other drive types are unavailable.");
        return path.Length == 3 ? path : path.TrimEnd('\\');
    }

    internal static bool SafePathExists(string path)
    {
        path = Full(path);
        string current = Path.GetPathRoot(path);
        foreach (string segment in path.Substring(current.Length).Split('\\'))
        {
            if (segment.Length == 0) continue;
            current = Path.Combine(current, segment);
            try
            {
                if ((File.GetAttributes(current) & FileAttributes.ReparsePoint) != 0)
                    throw new IOException("LaTeX inputs and work folders must not use symbolic links or reparse points.");
            }
            catch (FileNotFoundException) { return false; }
            catch (DirectoryNotFoundException) { return false; }
        }
        return true;
    }

    internal static FileStream OpenRegularFile(string path)
    {
        if (!SafePathExists(path)) throw new FileNotFoundException("A required LaTeX file is missing.");
        var stream = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.Read);
        try
        {
            Win32.FileInformation info;
            Win32.Check(Win32.GetFileInformationByHandle(stream.SafeFileHandle, out info), "Inspecting a LaTeX input");
            var resolved = new StringBuilder(32768);
            uint chars = Win32.GetFinalPathNameByHandle(stream.SafeFileHandle, resolved, (uint)resolved.Capacity, 0);
            if (chars == 0 || chars >= resolved.Capacity || (info.Attributes & (uint)(FileAttributes.ReparsePoint | FileAttributes.Directory)) != 0 ||
                info.LinkCount != 1 || !String.Equals(Full(resolved.ToString()), path, StringComparison.OrdinalIgnoreCase))
                throw new IOException("LaTeX inputs must be ordinary local files without aliases.");
            return stream;
        }
        catch { stream.Dispose(); throw; }
    }

    internal static string CopyFile(string from, string to, long maxBytes, out long size, bool hash)
    {
        using (var input = OpenRegularFile(from))
        {
            size = input.Length;
            if (size > maxBytes) throw new IOException("LaTeX input files exceeded the job's storage limit.");
            using (var output = new FileStream(to, FileMode.CreateNew, FileAccess.Write, FileShare.None)) input.CopyTo(output);
        }
        if (!hash) return null;
        using (var sha = SHA256.Create())
        using (var copy = File.OpenRead(to)) return BitConverter.ToString(sha.ComputeHash(copy)).Replace("-", "").ToLowerInvariant();
    }
}

internal sealed class JobLayout : IDisposable
{
    private static readonly Regex Name = new Regex(@"\Apolymath-latex-([a-f0-9]{32})\z", RegexOptions.CultureInvariant);
    internal readonly string Work, Source, Runtime, Output, Cache, Temp;
    internal readonly string ProfileName;
    private string RoamingAppData { get { return Path.Combine(Cache, "AppData", "Roaming"); } }
    private string LocalAppData { get { return Path.Combine(Cache, "AppData", "Local"); } }
    private readonly SecurityIdentifier owner;
    private readonly FileStream claim;

    internal JobLayout(string work)
    {
        Work = LocalPath.Full(work);
        var name = Name.Match(Path.GetFileName(Work));
        string temp = LocalPath.Full(Path.GetTempPath());
        if (!name.Success || !String.Equals(Path.GetDirectoryName(Work), temp, StringComparison.OrdinalIgnoreCase) ||
            !LocalPath.SafePathExists(Work) || !Directory.Exists(Work)) throw new IOException("The LaTeX job folder must be a temporary Polymath folder.");
        using (var identity = WindowsIdentity.GetCurrent()) owner = identity.User;
        if (!owner.Equals(Directory.GetAccessControl(Work, AccessControlSections.Owner).GetOwner(typeof(SecurityIdentifier))))
            throw new IOException("The LaTeX job folder must belong to the current user.");
        foreach (string child in Directory.EnumerateFileSystemEntries(Work))
        {
            if (Path.GetFileName(child) != "compiler.log" || (File.GetAttributes(child) & (FileAttributes.ReparsePoint | FileAttributes.Directory)) != 0)
                throw new IOException("The LaTeX job folder already contains build files.");
        }
        claim = new FileStream(Path.Combine(Work, ".polymath-job"), FileMode.CreateNew, FileAccess.Write, FileShare.None);
        ProfileName = "Polymath.LaTeX." + name.Groups[1].Value;
        Source = Path.Combine(Work, "source");
        Runtime = Path.Combine(Work, "runtime");
        Output = Path.Combine(Work, "output");
        Cache = Path.Combine(Work, "cache");
        Temp = Path.Combine(Work, "temp");
    }

    internal void CreateDirectories(SecurityIdentifier container)
    {
        var paths = new[] { Source, Runtime, Output, Cache, Temp };
        var parentAcl = Permissions();
        parentAcl.AddAccessRule(new FileSystemAccessRule(container, FileSystemRights.Traverse | FileSystemRights.ReadAttributes,
            AccessControlType.Allow));
        Directory.SetAccessControl(Work, parentAcl);
        foreach (string path in paths)
        {
            bool writable = path != Source && path != Runtime;
            var acl = Permissions();
            acl.AddAccessRule(Rule(container, writable ? FileSystemRights.Modify : FileSystemRights.ReadAndExecute));
            if (File.Exists(path) || Directory.Exists(path)) throw new IOException("The private LaTeX directory already exists.");
            Directory.CreateDirectory(path, acl);
            if (writable) SetLowIntegrity(path);
        }
        // Known-folder discovery uses the redirected profile hierarchy even with a separate TeX cache override.
        Directory.CreateDirectory(RoamingAppData);
        Directory.CreateDirectory(Path.Combine(LocalAppData, "Packages", ProfileName, "AC", "Temp"));
    }

    internal string EnvironmentBlock()
    {
        string system = Environment.GetFolderPath(Environment.SpecialFolder.Windows);
        var variables = new SortedDictionary<string, string>(StringComparer.OrdinalIgnoreCase) {
            { "APPDATA", RoamingAppData }, { "HOME", Cache }, { "LOCALAPPDATA", LocalAppData }, { "PATH", Path.Combine(system, "System32") },
            { "SystemRoot", system }, { "TECTONIC_CACHE_DIR", Cache }, { "TECTONIC_UNTRUSTED_MODE", "1" },
            { "TEMP", Temp }, { "TMP", Temp }, { "USERPROFILE", Cache }, { "WINDIR", system }
        };
        return String.Join("\0", variables.Select(entry => entry.Key + "=" + entry.Value)) + "\0\0";
    }

    private DirectorySecurity Permissions()
    {
        var acl = new DirectorySecurity();
        acl.SetAccessRuleProtection(true, false);
        acl.AddAccessRule(Rule(owner, FileSystemRights.FullControl));
        acl.AddAccessRule(Rule(new SecurityIdentifier(WellKnownSidType.LocalSystemSid, null), FileSystemRights.FullControl));
        return acl;
    }

    private static FileSystemAccessRule Rule(SecurityIdentifier sid, FileSystemRights rights)
    {
        return new FileSystemAccessRule(sid, rights, InheritanceFlags.ContainerInherit | InheritanceFlags.ObjectInherit,
            PropagationFlags.None, AccessControlType.Allow);
    }

    private static void SetLowIntegrity(string path)
    {
        IntPtr descriptor;
        Win32.Check(Win32.ConvertStringSecurityDescriptorToSecurityDescriptor("S:(ML;OICI;NW;;;LW)", 1, out descriptor, IntPtr.Zero),
            "Preparing the LaTeX work integrity label");
        try
        {
            bool present, defaulted;
            IntPtr sacl;
            Win32.Check(Win32.GetSecurityDescriptorSacl(descriptor, out present, out sacl, out defaulted) && present,
                "Reading the LaTeX work integrity label");
            uint error = Win32.SetNamedSecurityInfo(path, 1, 0x10, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, sacl);
            if (error != 0) throw new IOException("Could not mark the private LaTeX output writable (Windows error " + error + ").");
        }
        finally { Win32.LocalFree(descriptor); }
    }

    public void Dispose() { claim.Dispose(); }
}

internal sealed class TexProject
{
    private const long MaxSource = 16L * 1024 * 1024, MaxProject = 32L * 1024 * 1024;
    private const int MaxFiles = 1024, MaxDepth = 16;
    private static readonly char[] InvalidName = Path.GetInvalidFileNameChars();
    private static readonly Dictionary<string, string[]> Extensions = new Dictionary<string, string[]>(StringComparer.Ordinal) {
        { "input", new[] { "", ".tex" } }, { "include", new[] { ".tex" } },
        { "includegraphics", new[] { ".pdf", ".png", ".jpg", ".jpeg", ".eps" } },
        { "bibliography", new[] { ".bib" } }, { "addbibresource", new[] { ".bib" } },
        { "bibliographystyle", new[] { ".bst" } }, { "usepackage", new[] { ".sty" } },
        { "RequirePackage", new[] { ".sty" } }, { "documentclass", new[] { ".cls" } }, { "LoadClass", new[] { ".cls" } }
    };
    private readonly string originalRoot, copyRoot;
    private readonly Func<bool> cancelled;
    private readonly HashSet<string> copied = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
    private long bytes;

    private TexProject(string root, string copy, Func<bool> cancelled) { originalRoot = root; copyRoot = copy; this.cancelled = cancelled; }

    internal static string Copy(string mainFile, string copy, Func<bool> cancelled)
    {
        string original = LocalPath.Full(mainFile);
        string extension = Path.GetExtension(original).ToLowerInvariant();
        if (extension != ".tex" && extension != ".latex" && extension != ".ltx") throw new IOException("Choose a saved LaTeX source file.");
        string filename = Path.GetFileName(original);
        CheckSegment(filename);
        var project = new TexProject(Path.GetDirectoryName(original), copy, cancelled);
        project.CopyFile(filename, true, 0);
        return Path.Combine(copy, filename);
    }

    private void CopyFile(string relative, bool parseTex, int depth)
    {
        if (cancelled()) throw new IOException("LaTeX compilation cancelled.");
        if (!copied.Add(relative)) return;
        if (depth > MaxDepth || copied.Count > MaxFiles) throw new IOException("LaTeX references too many nested project files.");
        string from = Path.Combine(originalRoot, relative);
        string to = Path.Combine(copyRoot, relative);
        Directory.CreateDirectory(Path.GetDirectoryName(to));
        long size;
        LocalPath.CopyFile(from, to, Math.Min(MaxProject - bytes, parseTex ? MaxSource : MaxProject), out size, false);
        bytes += size;
        if (!parseTex) return;
        foreach (var item in References(File.ReadAllText(to)))
        {
            string relativeInput = LiteralPath(item.Value);
            if (relativeInput == null) continue;
            string extension = Path.GetExtension(relativeInput);
            var options = extension.Length == 0 ? Extensions[item.Key].Select(suffix => relativeInput + suffix) : new[] { relativeInput };
            foreach (string option in options)
            {
                if (!LocalPath.SafePathExists(Path.Combine(originalRoot, option))) continue;
                bool scan = item.Key != "includegraphics" && item.Key != "bibliography" && item.Key != "addbibresource" && item.Key != "bibliographystyle";
                CopyFile(option, scan, depth + 1);
                break;
            }
        }
    }

    private static string LiteralPath(string token)
    {
        token = token.Trim();
        if (token.Length == 0 || token.IndexOfAny(new[] { '\\', '{', '}', '#', '$' }) >= 0) return null; // Calculated TeX paths are not staged.
        if (token.Length > 220 || token.StartsWith("/", StringComparison.Ordinal) || token.IndexOf(':') >= 0)
            throw new IOException("LaTeX dependencies must be relative paths within the source folder.");
        string[] segments = token.Split('/');
        if (segments.Length > MaxDepth) throw new IOException("LaTeX dependency paths exceed the nesting limit.");
        foreach (string segment in segments) CheckSegment(segment);
        return String.Join("\\", segments);
    }

    private static void CheckSegment(string segment)
    {
        if (String.IsNullOrEmpty(segment) || segment == "." || segment == ".." || segment.EndsWith(".", StringComparison.Ordinal) ||
            segment.EndsWith(" ", StringComparison.Ordinal) || segment.IndexOfAny(InvalidName) >= 0 || LocalPath.IsDeviceName(segment))
            throw new IOException("LaTeX dependencies must use ordinary relative file names.");
    }

    private static IEnumerable<KeyValuePair<string, string>> References(string text)
    {
        for (int at = 0; at < text.Length;)
        {
            char ch = text[at++];
            if (ch == '%') { SkipLine(text, ref at); continue; }
            if (ch != '\\' || at >= text.Length) continue;
            int commandStart = at;
            while (at < text.Length && IsCommandLetter(text[at])) at++;
            if (at == commandStart) { at++; continue; } // A control symbol such as \\ or \%.
            string command = text.Substring(commandStart, at - commandStart);
            if (command == "verb") { SkipInlineVerbatim(text, ref at); continue; }
            if (command == "begin")
            {
                string environment = ReadArgument(text, ref at, false);
                if (environment == "verbatim" || environment == "verbatim*" || environment == "Verbatim" ||
                    environment == "lstlisting" || environment == "minted" || environment == "comment")
                {
                    string end = "\\end{" + environment + "}";
                    int stop = text.IndexOf(end, at, StringComparison.Ordinal);
                    at = stop < 0 ? text.Length : stop + end.Length;
                }
                continue;
            }
            if (!Extensions.ContainsKey(command)) continue;
            string argument = ReadArgument(text, ref at, command == "input");
            if (argument == null) continue;
            bool list = command == "usepackage" || command == "RequirePackage" || command == "bibliography";
            foreach (string reference in list ? argument.Split(',') : new[] { argument })
                yield return new KeyValuePair<string, string>(command, reference);
        }
    }

    private static string ReadArgument(string text, ref int at, bool unbraced)
    {
        if (at < text.Length && text[at] == '*') at++;
        SkipTrivia(text, ref at);
        if (at < text.Length && text[at] == '[')
        {
            if (ReadGroup(text, ref at, '[', ']') == null) return null;
            SkipTrivia(text, ref at);
        }
        if (at == text.Length) return null;
        if (text[at] == '{') return ReadGroup(text, ref at, '{', '}');
        if (!unbraced || text[at] == '\\') return null;
        int start = at;
        while (at < text.Length && !Char.IsWhiteSpace(text[at]) && text[at] != '%' && text[at] != '\\' && text[at] != '}') at++;
        return text.Substring(start, at - start);
    }

    private static string ReadGroup(string text, ref int at, char open, char close)
    {
        var value = new StringBuilder();
        int depth = 1;
        at++;
        while (at < text.Length)
        {
            char ch = text[at++];
            if (ch == '%') { SkipLine(text, ref at); continue; }
            if (ch == close && --depth == 0) return value.ToString();
            if (ch == open) depth++;
            if (value.Length >= 4096) return null;
            value.Append(ch);
        }
        return null;
    }

    private static bool IsCommandLetter(char ch) { return (ch >= 'a' && ch <= 'z') || (ch >= 'A' && ch <= 'Z') || ch == '@'; }

    private static void SkipTrivia(string text, ref int at)
    {
        while (at < text.Length)
        {
            if (text[at] == '%') SkipLine(text, ref at);
            else if (Char.IsWhiteSpace(text[at])) at++;
            else break;
        }
    }

    private static void SkipLine(string text, ref int at)
    {
        while (at < text.Length && text[at] != '\n' && text[at] != '\r') at++;
    }

    private static void SkipInlineVerbatim(string text, ref int at)
    {
        if (at < text.Length && text[at] == '*') at++;
        if (at >= text.Length) return;
        char delimiter = text[at++];
        while (at < text.Length && text[at] != delimiter && text[at] != '\n' && text[at] != '\r') at++;
        if (at < text.Length && text[at] == delimiter) at++;
    }
}

internal static class Program
{
    private const string CompilerHash = "99ffcfdbf1ebf8bdda9e791942e3d06aedb12463fddc33f07de6f5211c8bf08d";
    private const string BundleHash = "d27794e7d1961167351e070378cacbf71134dfd5021c30b53c0e1d5dca9eff0c";
    private const long RuntimeLimit = 64L * 1024 * 1024;

    private static int Main(string[] args)
    {
        Console.OutputEncoding = new UTF8Encoding(false);
        try
        {
            if (args.Length == 2 && args[0] == "--self-test") return Test(args[1]);
            if (args.Length == 1 && args[0] == "--path-self-test") { TestPaths(); return 0; }
            if (args.Length == 2 && args[0] == "--validate-path") { LocalPath.Full(args[1]); return 0; }
            if (args.Length == 2 && args[0] == "--validate-directory")
            {
                string directory = LocalPath.Full(args[1]);
                if (!LocalPath.SafePathExists(directory) || !Directory.Exists(directory))
                    throw new IOException("The local LaTeX work directory is unavailable.");
                return 0;
            }
            if (args.Length == 2 && args[0] == "--validate-source")
            {
                using (var file = LocalPath.OpenRegularFile(LocalPath.Full(args[1])))
                    if (file.Length > 16L * 1024 * 1024) throw new IOException("LaTeX source must be a regular file no larger than 16 MB.");
                return 0;
            }
            if (args.Length == 2 && args[0] == "--validate-runtime")
            {
                string runtime = LocalPath.Full(args[1]);
                using (LocalPath.OpenRegularFile(Path.Combine(runtime, "tectonic.exe"))) { }
                using (LocalPath.OpenRegularFile(Path.Combine(runtime, "resources.zip"))) { }
                return 0;
            }
            if (args.Length == 3 && args[0] == "--tree-test-worker") return TreeWorker(args[1], args[2]);
            if ((args.Length == 9 || args.Length == 10) && args[0] == "--compile" && args[1] == "--runtime" &&
                args[3] == "--source" && args[5] == "--work" && args[7] == "--timeout")
            {
                int timeout;
                if (!Int32.TryParse(args[8], out timeout) || timeout < 1 || timeout > 120) return 2;
                if (args.Length == 10 && args[9] != "--cancel-on-pipe-close") return 2;
                return Compile(args[2], args[4], args[6], timeout, args.Length == 10);
            }
            return 2;
        }
        catch (IOException error) { Console.Error.WriteLine(error.Message); return 1; }
        catch (Exception error) { Console.Error.WriteLine("Windows LaTeX sandbox failed: " + error.GetType().Name + "."); return 1; }
    }

    private static int Compile(string runtime, string source, string work, int timeout, bool watchPipe)
    {
        runtime = LocalPath.Full(runtime);
        source = LocalPath.Full(source);
        work = LocalPath.Full(work);
        int cancelled = 0;
        if (watchPipe)
        {
            new Thread(() => {
                try { Console.OpenStandardInput().ReadByte(); }
                catch (IOException) { }
                Interlocked.Exchange(ref cancelled, 1);
            }) { IsBackground = true }.Start();
        }
        Func<bool> isCancelled = () => Volatile.Read(ref cancelled) != 0;
        using (var layout = new JobLayout(work))
        using (var profile = new AppContainerProfile(layout.ProfileName))
        {
            layout.CreateDirectories(profile.Sid);
            string main = TexProject.Copy(source, layout.Source, isCancelled);
            string stagedCompiler = Path.Combine(layout.Runtime, "tectonic.exe");
            string stagedBundle = Path.Combine(layout.Runtime, "resources.zip");
            long compilerBytes, bundleBytes;
            string digest = LocalPath.CopyFile(Path.Combine(runtime, "tectonic.exe"), stagedCompiler, RuntimeLimit, out compilerBytes, true);
            if (digest != CompilerHash) throw new IOException("The Windows LaTeX compiler does not match the pinned release.");
            digest = LocalPath.CopyFile(Path.Combine(runtime, "resources.zip"), stagedBundle, RuntimeLimit - compilerBytes, out bundleBytes, true);
            if (digest != BundleHash) throw new IOException("The Windows LaTeX resources do not match the pinned release.");
            if (isCancelled()) throw new IOException("LaTeX compilation cancelled.");
            int result = SandboxProcess.Run(profile, stagedCompiler, new[] { "--untrusted", "--only-cached", "--color", "never", "--keep-logs",
                "--bundle", new Uri(stagedBundle).AbsoluteUri, "--outdir", layout.Output, main },
                layout, timeout, isCancelled, Console.OpenStandardOutput());
            if (result != 0) return result;
            using (var pdf = LocalPath.OpenRegularFile(Path.Combine(layout.Output, Path.GetFileNameWithoutExtension(main) + ".pdf")))
            {
                byte[] header = new byte[5];
                if (pdf.Length > 64L * 1024 * 1024 || pdf.Read(header, 0, header.Length) != header.Length ||
                    Encoding.ASCII.GetString(header) != "%PDF-") throw new IOException("LaTeX did not produce a valid PDF within its output limit.");
            }
            return 0;
        }
    }

    private static string CreateTemporary(string prefix)
    {
        string path = Path.Combine(LocalPath.Full(Path.GetTempPath()), prefix + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(path);
        return path;
    }

    private static void Need(bool ok, string action) { if (!ok) throw new IOException("Sandbox test failed: " + action + "."); }

    private static void TestPaths()
    {
        int driveChecks = 0;
        Func<string, uint> fixedDrive = root => { driveChecks++; return 3; };
        foreach (string invalid in new[] { @"\\synthetic\share\source.tex", @"\\?\UNC\synthetic\share\source.tex",
            @"\\.\C:\source.tex", @"\\?\GLOBALROOT\Device\source.tex", "//synthetic/share/source.tex", @"C:\folder\NUL.tex" })
        {
            try { LocalPath.Full(invalid, fixedDrive); }
            catch (IOException) { continue; }
            Need(false, "reject a UNC or device path before drive inspection");
        }
        Need(driveChecks == 0, "invalid paths do not reach drive inspection");
        Need(LocalPath.Full(@"C:\synthetic\source.tex", fixedDrive) == @"C:\synthetic\source.tex" &&
            LocalPath.Full(@"\\?\C:\synthetic\source.tex", fixedDrive) == @"C:\synthetic\source.tex", "normal and verbatim local paths");
        bool denied = false;
        try { LocalPath.Full(@"Z:\synthetic\source.tex", root => { Need(root == @"Z:\", "inspect drive root only"); return 4; }); }
        catch (IOException error) { denied = error.Message.Contains("Network"); }
        Need(denied, "reject a mapped network drive");
        Console.WriteLine("PASS synthetic UNC/device rejection, mapped drive rejection and fixed-drive path forms");
    }

    private static string StageProbe(string probe, JobLayout layout)
    {
        string executable = Path.Combine(layout.Runtime, "probe.exe");
        long size;
        LocalPath.CopyFile(LocalPath.Full(probe), executable, 1024 * 1024, out size, false);
        return executable;
    }

    private static int Test(string probe)
    {
        string project = CreateTemporary("polymath-sandbox-fixture-");
        string work = CreateTemporary("polymath-latex-");
        string external = CreateTemporary("polymath-sandbox-outside-");
        try
        {
            string main = Path.Combine(project, "main file.tex");
            string secret = Path.Combine(external, "synthetic-private.txt");
            File.WriteAllText(secret, "Synthetic private fixture");
            File.WriteAllText(Path.Combine(project, "unrelated.tex"), "Synthetic unrelated file");
            Directory.CreateDirectory(Path.Combine(project, "chapters"));
            var original = "\\documentclass{article}\n% \\input{unrelated}\n\\verb|\\input{unrelated}|\n" +
                "\\begin{verbatim}\\input{unrelated}\\end{verbatim}\n\\input{chapters/chapter}\n\\usepackage{local}";
            File.WriteAllText(main, original);
            File.WriteAllText(Path.Combine(project, "chapters", "chapter.tex"), "\\input{extra}");
            File.WriteAllText(Path.Combine(project, "extra.tex"), "Synthetic nested chapter");
            File.WriteAllText(Path.Combine(project, "local.sty"), "Synthetic style");
            using (var layout = new JobLayout(work))
            using (var profile = new AppContainerProfile(layout.ProfileName))
            {
                layout.CreateDirectories(profile.Sid);
                string input = TexProject.Copy(main, layout.Source, () => false);
                Need(File.ReadAllText(input) == original && File.Exists(Path.Combine(layout.Source, "extra.tex")) &&
                    File.Exists(Path.Combine(layout.Source, "chapters", "chapter.tex")) && File.Exists(Path.Combine(layout.Source, "local.sty")) &&
                    !File.Exists(Path.Combine(layout.Source, "unrelated.tex")), "literal dependency staging");
                var listener = new TcpListener(IPAddress.Loopback, 0);
                listener.Start();
                try
                {
                    int port = ((IPEndPoint)listener.LocalEndpoint).Port;
                    using (var control = new TcpClient())
                    {
                        control.Connect(IPAddress.Loopback, port);
                        listener.AcceptTcpClient().Dispose();
                    }
                    string predictedOutput = Path.Combine(layout.Output, "probe-result.txt");
                    int result = SandboxProcess.Run(profile, StageProbe(probe, layout), new[] { "--access", secret, input, predictedOutput, port.ToString() },
                        layout, 8, () => false, Console.OpenStandardOutput());
                    Need(result == 0 && File.ReadAllText(predictedOutput) == "probe output" && !listener.Pending(), "AppContainer isolation");
                    Need(File.ReadAllText(main) == original && File.ReadAllText(secret) == "Synthetic private fixture", "original files preserved");
                }
                finally { listener.Stop(); }
            }
            TestTree(probe);
            Console.WriteLine("PASS literal dependency closure, capability-free token, writable output, read-only source, private-file denial, loopback denial and descendant cancellation");
            return 0;
        }
        finally
        {
            Directory.Delete(work, true);
            Directory.Delete(project, true);
            Directory.Delete(external, true);
        }
    }

    private static int TreeWorker(string probe, string work)
    {
        using (var layout = new JobLayout(work))
        using (var profile = new AppContainerProfile(layout.ProfileName))
        {
            layout.CreateDirectories(profile.Sid);
            return SandboxProcess.Run(profile, StageProbe(probe, layout), new[] { "--spawn-tree", Path.Combine(layout.Output, "tree.txt") },
                layout, 15, () => false, Console.OpenStandardOutput());
        }
    }

    private static void TestTree(string probe)
    {
        string work = CreateTemporary("polymath-latex-");
        string profile = "Polymath.LaTeX." + Path.GetFileName(work).Substring("polymath-latex-".Length);
        try
        {
            string ownExe;
            using (var current = Process.GetCurrentProcess()) ownExe = current.MainModule.FileName;
            var info = new ProcessStartInfo(ownExe, "--tree-test-worker " + SandboxProcess.Quote(LocalPath.Full(probe)) + " " + SandboxProcess.Quote(work)) {
                UseShellExecute = false, CreateNoWindow = true
            };
            using (var wrapper = Process.Start(info))
            {
                try
                {
                    string report = Path.Combine(work, "output", "tree.txt");
                    Stopwatch clock = Stopwatch.StartNew();
                    int[] ids = null;
                    while (clock.ElapsedMilliseconds < 5000 && !wrapper.HasExited)
                    {
                        if (File.Exists(report))
                        {
                            try { ids = File.ReadAllText(report).Split(' ').Select(Int32.Parse).ToArray(); break; }
                            catch (IOException) { }
                        }
                        Thread.Sleep(25);
                    }
                    Need(ids != null && ids.Length == 2, "sandbox descendant launched");
                    using (var child = Process.GetProcessById(ids[0]))
                    using (var grandchild = Process.GetProcessById(ids[1]))
                    {
                        Need(!child.HasExited && !grandchild.HasExited, "sandbox tree alive before cancellation");
                        wrapper.Kill();
                        Need(wrapper.WaitForExit(3000) && child.WaitForExit(3000) && grandchild.WaitForExit(3000), "job close reaped child and grandchild");
                    }
                }
                finally { if (!wrapper.HasExited) { wrapper.Kill(); wrapper.WaitForExit(3000); } }
            }
        }
        finally
        {
            Win32.DeleteAppContainerProfile(profile);
            Directory.Delete(work, true);
        }
    }
}
