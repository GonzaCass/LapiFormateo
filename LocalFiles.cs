using System.Diagnostics;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

namespace PostFormateo;

internal static class LocalFiles
{
    internal static readonly string State = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "PostFormateo");
    internal static readonly JsonSerializerOptions Json = new() { WriteIndented = true };
    internal static readonly StringComparer Paths = StringComparer.OrdinalIgnoreCase;

    internal static string Full(string path)
    {
        if (!Path.IsPathFullyQualified(path)) throw new IOException("Elegí una ruta absoluta.");
        return Path.TrimEndingDirectorySeparator(Path.GetFullPath(path));
    }

    internal static bool Inside(string root, string path) =>
        Paths.Equals(root, path) || path.StartsWith(Path.EndsInDirectorySeparator(root) ? root : root + Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase);

    internal static string Child(string root, string relative)
    {
        if (string.IsNullOrWhiteSpace(relative) || Path.IsPathRooted(relative) ||
            relative.Split('\\', '/').Any(p => p is "" or "." or ".." || p.EndsWith('.') || p.EndsWith(' ') || p.IndexOfAny(Path.GetInvalidFileNameChars()) >= 0 ||
                System.Text.RegularExpressions.Regex.IsMatch(p.Split('.')[0], @"^(CON|PRN|AUX|NUL|COM[0-9¹²³]|LPT[0-9¹²³]|CONIN\$|CONOUT\$)$", System.Text.RegularExpressions.RegexOptions.IgnoreCase)))
            throw new IOException("Ruta inválida en el respaldo: " + relative);
        var full = Full(Path.Combine(root, relative));
        if (!Inside(root, full) || Paths.Equals(full, root)) throw new IOException("La ruta sale de la carpeta elegida.");
        return full;
    }

    internal static FileAttributes? Attributes(string path)
    {
        try { return File.GetAttributes(path); }
        catch (FileNotFoundException) { return null; }
        catch (DirectoryNotFoundException) { return null; }
    }

    internal static void CheckPath(string path)
    {
        var item = Full(path);
        while (true)
        {
            if (Attributes(item) is FileAttributes attributes && attributes.HasFlag(FileAttributes.ReparsePoint))
                throw new IOException("La ruta incluye un enlace o un archivo administrado por sincronización: " + item);
            var parent = Path.GetDirectoryName(item);
            if (string.IsNullOrEmpty(parent) || Paths.Equals(parent, item)) return;
            item = parent;
        }
    }

    internal static void PrepareDirectory(string path)
    {
        CheckPath(path);
        Directory.CreateDirectory(path);
        CheckPath(path);
    }

    internal static void WriteJson<T>(string path, T value)
    {
        PrepareDirectory(Path.GetDirectoryName(path)!);
        CheckPath(path);
        var temp = path + "." + Guid.NewGuid().ToString("N") + ".tmp";
        try
        {
            using (var stream = new FileStream(temp, FileMode.CreateNew, FileAccess.Write, FileShare.None))
            {
                JsonSerializer.Serialize(stream, value, Json);
                stream.Flush(true);
            }
            File.Move(temp, path, true);
        }
        finally { File.Delete(temp); }
    }

    internal static T ReadJson<T>(string path)
    {
        CheckPath(path);
        using var stream = File.OpenRead(path);
        return JsonSerializer.Deserialize<T>(stream, Json) ?? throw new IOException("El archivo está vacío: " + path);
    }

    internal static string Hash(string path, CancellationToken token)
    {
        using var hash = IncrementalHash.CreateHash(HashAlgorithmName.SHA256);
        using var input = File.OpenRead(path);
        var buffer = new byte[256 * 1024];
        int count;
        while ((count = input.Read(buffer)) > 0)
        {
            token.ThrowIfCancellationRequested();
            hash.AppendData(buffer, 0, count);
        }
        return Convert.ToHexString(hash.GetHashAndReset());
    }

    internal static string CopyVerified(string source, string target, CancellationToken token, string? expected = null, string? previous = null)
    {
        CheckPath(source);
        CheckPath(target);
        PrepareDirectory(Path.GetDirectoryName(target)!);
        var temp = Path.Combine(Path.GetDirectoryName(target)!, ".postformateo-" + Guid.NewGuid().ToString("N") + ".tmp");
        try
        {
            using var hash = IncrementalHash.CreateHash(HashAlgorithmName.SHA256);
            using (var input = new FileStream(source, FileMode.Open, FileAccess.Read, FileShare.Read))
            using (var output = new FileStream(temp, FileMode.CreateNew, FileAccess.Write, FileShare.None))
            {
                var buffer = new byte[256 * 1024];
                int count;
                while ((count = input.Read(buffer)) > 0)
                {
                    token.ThrowIfCancellationRequested();
                    output.Write(buffer, 0, count);
                    hash.AppendData(buffer, 0, count);
                }
                output.Flush(true);
            }
            var checksum = Convert.ToHexString(hash.GetHashAndReset());
            if ((expected != null && !Paths.Equals(expected, checksum)) || !Paths.Equals(checksum, Hash(temp, token)))
                throw new IOException("No coincide SHA-256: " + source);
            File.SetLastWriteTimeUtc(temp, File.GetLastWriteTimeUtc(source));
            token.ThrowIfCancellationRequested();
            if (previous != null)
            {
                PrepareDirectory(Path.GetDirectoryName(previous)!);
                CheckPath(previous);
                if (Attributes(previous) != null) throw new IOException("Ya existe la copia anterior: " + previous);
                File.Replace(temp, target, previous);
            }
            else File.Move(temp, target, false);
            return checksum;
        }
        finally { File.Delete(temp); }
    }

    internal static IEnumerable<string> Walk(string root, Func<string, bool, bool> include, Action<string> issue, CancellationToken token)
    {
        var folders = new Stack<string>();
        folders.Push(root);
        while (folders.TryPop(out var dir))
        {
            token.ThrowIfCancellationRequested();
            string[] entries;
            try { CheckPath(dir); entries = Directory.GetFileSystemEntries(dir); }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { issue(dir + " — " + ex.Message); continue; }
            foreach (var path in entries)
            {
                token.ThrowIfCancellationRequested();
                FileAttributes attributes;
                try { attributes = File.GetAttributes(path); }
                catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { issue(path + " — " + ex.Message); continue; }
                bool folder = attributes.HasFlag(FileAttributes.Directory);
                if (!include(Path.GetRelativePath(root, path), folder)) continue;
                if (attributes.HasFlag(FileAttributes.ReparsePoint)) { issue(path + " — enlace o archivo sincronizado omitido."); continue; }
                if (folder) folders.Push(path);
                yield return path;
            }
        }
    }
}

internal sealed record ProcessResult(int Code, string Output, string Error)
{
    internal string Details => (Output + "\n" + Error).Trim();
}

internal static class Commands
{
    internal static string Tool(string file) => Path.Combine(Environment.SystemDirectory, file);

    internal static async Task<ProcessResult> Run(string file, IEnumerable<string> args, CancellationToken token, IReadOnlyDictionary<string, string>? variables = null)
    {
        token.ThrowIfCancellationRequested();
        var start = new ProcessStartInfo(file) { UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true, RedirectStandardError = true };
        foreach (var arg in args) start.ArgumentList.Add(arg);
        if (variables != null)
            foreach (var pair in variables) start.Environment[pair.Key] = pair.Value;
        if (file.EndsWith("powershell.exe", StringComparison.OrdinalIgnoreCase) || file.EndsWith("winget.exe", StringComparison.OrdinalIgnoreCase))
            start.StandardOutputEncoding = start.StandardErrorEncoding = Encoding.UTF8;
        using var process = Process.Start(start) ?? throw new IOException("No se pudo iniciar " + file);
        var output = process.StandardOutput.ReadToEndAsync();
        var errors = process.StandardError.ReadToEndAsync();
        // Once a native tool starts, let it finish. Interrupting an installer can leave Windows in a partial state.
        await process.WaitForExitAsync();
        return new(process.ExitCode, (await output).Trim(), (await errors).Trim());
    }

    internal static Task<ProcessResult> PowerShell(string script, CancellationToken token, IReadOnlyDictionary<string, string>? variables = null)
    {
        const string prefix = "$ErrorActionPreference='Stop'; [Console]::OutputEncoding=[Text.UTF8Encoding]::new($false); $ProgressPreference='SilentlyContinue'; ";
        var encoded = Convert.ToBase64String(Encoding.Unicode.GetBytes(prefix + script));
        return Run(Tool(@"WindowsPowerShell\v1.0\powershell.exe"), ["-NoLogo", "-NoProfile", "-NonInteractive", "-EncodedCommand", encoded], token, variables);
    }

    internal static string Require(ProcessResult result)
    {
        if (result.Code != 0) throw new IOException($"Código 0x{result.Code:X8}. {result.Details}");
        return result.Output;
    }

    internal static void Open(string path) => Process.Start(new ProcessStartInfo(path) { UseShellExecute = true });
}
