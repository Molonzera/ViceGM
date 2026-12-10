// OptiScaler on/off for ViceGM's mod menu (Tools page).
//
// OptiScaler (https://github.com/optiscaler/OptiScaler, GPL-3.0) is not shipped with ViceGM: the menu downloads its
// latest official release from GitHub when it is turned on, keeps it in %LOCALAPPDATA%\victory-rx580\optiscaler, and
// copies it beside victory.exe with OptiScaler.dll as dxgi.dll (the way its own install does). Every file it puts there
// is listed in vicegm_optiscaler.txt, and turning it off removes those files and nothing else; a file that is already
// there is never overwritten. It takes effect at the next start of the game. OptiScaler's own menu key is moved from
// Insert (which also shows this menu) to Home.
using System.Diagnostics;
using System.IO.Compression;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace ModMenu;

static class Opti
{
    const string Api = "https://api.github.com/repos/optiscaler/OptiScaler/releases/latest";
    const string Manifest = "vicegm_optiscaler.txt";
    const string Gone = ".vicegm-del";
    static readonly string Cache = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "victory-rx580", "optiscaler");

    /// The folder of victory.exe: the running game's, else the Old Wolf layout beside the menu (..\simo).
    public static string GameDir()
    {
        try
        {
            var p = Process.GetProcessesByName("victory").FirstOrDefault();
            if (p?.MainModule?.FileName is { } exe) return Path.GetDirectoryName(exe);
        }
        catch (Exception) { }
        foreach (var up in new[] { Path.Combine("..", "simo"), Path.Combine("..", "..", "..", "..", "..", "..", "target", "release") })
        {
            string d = Path.GetFullPath(Path.Combine(AppContext.BaseDirectory, up));
            if (File.Exists(Path.Combine(d, "victory.exe"))) return d;
        }
        return null;
    }

    public static bool Installed(string dir) =>
        dir != null && File.Exists(Path.Combine(dir, Manifest)) && File.Exists(Path.Combine(dir, "dxgi.dll"));

    public static string Install(string dir, Action<string> progress)
    {
        Sweep(dir);
        string root = Release(progress);
        var copied = new List<string>();
        var kept = new List<string>();
        foreach (var src in Directory.EnumerateFiles(root, "*", SearchOption.AllDirectories))
        {
            string rel = Path.GetRelativePath(root, src);
            string ext = Path.GetExtension(rel).ToLowerInvariant();
            if (ext is ".bat" or ".sh" or ".cmd") continue; // its setup scripts: the menu is the setup here
            if (rel.Equals("OptiScaler.dll", StringComparison.OrdinalIgnoreCase)) rel = "dxgi.dll";
            string dst = Path.Combine(dir, rel);
            if (File.Exists(dst)) { kept.Add(rel); continue; }
            Directory.CreateDirectory(Path.GetDirectoryName(dst));
            File.Copy(src, dst);
            copied.Add(rel);
        }
        if (!copied.Contains("dxgi.dll"))
        {
            Undo(dir, copied);
            return "OptiScaler: a dxgi.dll is already beside victory.exe; nothing installed";
        }
        // Insert shows ViceGM's menu: OptiScaler's own menu goes to Home (virtual key 0x24).
        string ini = Path.Combine(dir, "OptiScaler.ini");
        if (copied.Contains("OptiScaler.ini"))
        {
            string text = File.ReadAllText(ini);
            var key = new Regex(@"^ShortcutKey\s*=.*$", RegexOptions.Multiline);
            if (key.IsMatch(text)) File.WriteAllText(ini, key.Replace(text, "ShortcutKey=0x24", 1));
        }
        File.WriteAllLines(Path.Combine(dir, Manifest), new[] { "# files ViceGM's menu put here for OptiScaler; turning it off removes them" }.Concat(copied));
        return kept.Count == 0 ? "OptiScaler: ON at the next start (menu: Home)"
            : $"OptiScaler: ON at the next start; kept {kept.Count} file(s) already there";
    }

    public static string Remove(string dir)
    {
        string man = Path.Combine(dir, Manifest);
        var files = File.Exists(man) ? File.ReadAllLines(man).Where(l => l.Length > 0 && !l.StartsWith('#')).ToList() : new();
        int later = Undo(dir, files);
        File.Delete(man);
        return later == 0 ? "OptiScaler: OFF" : "OptiScaler: OFF at the next start (files in use)";
    }

    /// Deletes our files (a file in use, such as a loaded dxgi.dll, is renamed and deleted at the next install or
    /// removal) and the folders left empty. Returns how many were in use.
    static int Undo(string dir, IEnumerable<string> files)
    {
        int busy = 0;
        foreach (var rel in files)
        {
            string f = Path.GetFullPath(Path.Combine(dir, rel));
            if (!f.StartsWith(Path.GetFullPath(dir), StringComparison.OrdinalIgnoreCase) || !File.Exists(f)) continue;
            try { File.Delete(f); }
            catch (IOException) { File.Move(f, f + Gone, true); busy++; }
            catch (UnauthorizedAccessException) { File.Move(f, f + Gone, true); busy++; }
        }
        foreach (var d in files.Select(r => Path.GetDirectoryName(r)).Where(d => !string.IsNullOrEmpty(d)).Distinct().OrderByDescending(d => d.Length))
        {
            string full = Path.Combine(dir, d);
            if (Directory.Exists(full) && !Directory.EnumerateFileSystemEntries(full).Any()) Directory.Delete(full);
        }
        return busy;
    }

    /// Files an earlier removal could not delete while the game had them open.
    static void Sweep(string dir)
    {
        foreach (var f in Directory.EnumerateFiles(dir, "*" + Gone, SearchOption.AllDirectories))
            try { File.Delete(f); } catch (Exception) { }
    }

    /// The folder holding OptiScaler.dll of the latest release, downloaded and unpacked once.
    static string Release(Action<string> progress)
    {
        Directory.CreateDirectory(Cache);
        using var http = new HttpClient { Timeout = TimeSpan.FromMinutes(20) };
        http.DefaultRequestHeaders.UserAgent.ParseAdd("ViceGM-modmenu");
        string tag, url, name;
        try
        {
            using var doc = JsonDocument.Parse(http.GetStringAsync(Api).GetAwaiter().GetResult());
            tag = doc.RootElement.GetProperty("tag_name").GetString();
            var asset = doc.RootElement.GetProperty("assets").EnumerateArray()
                .First(a => a.GetProperty("name").GetString() is { } n && (n.EndsWith(".7z") || n.EndsWith(".zip")));
            url = asset.GetProperty("browser_download_url").GetString();
            name = asset.GetProperty("name").GetString();
        }
        catch (Exception) when (Unpacked(Directory.GetDirectories(Cache).OrderByDescending(d => d).FirstOrDefault()) is { } offline)
        {
            return offline; // no connection: the copy downloaded before
        }
        string into = Path.Combine(Cache, tag);
        if (Unpacked(into) is { } ready) return ready;
        string file = Path.Combine(Cache, name);
        if (!File.Exists(file))
        {
            progress($"OptiScaler: downloading {tag}...");
            string part = file + ".part";
            using (var resp = http.GetAsync(url, HttpCompletionOption.ResponseHeadersRead).GetAwaiter().GetResult())
            {
                resp.EnsureSuccessStatusCode();
                long total = resp.Content.Headers.ContentLength ?? 0, got = 0;
                int shown = -1;
                using var from = resp.Content.ReadAsStream();
                using var to = File.Create(part);
                var buf = new byte[1 << 16];
                for (int n; (n = from.Read(buf)) > 0;)
                {
                    to.Write(buf, 0, n);
                    got += n;
                    int pc = total > 0 ? (int)(got * 100 / total) : 0;
                    if (pc / 10 != shown) { shown = pc / 10; progress($"OptiScaler: downloading {tag}... {pc}%"); }
                }
            }
            File.Move(part, file, true);
        }
        progress("OptiScaler: unpacking...");
        if (Directory.Exists(into)) Directory.Delete(into, true);
        Directory.CreateDirectory(into);
        Unpack(file, into);
        return Unpacked(into) ?? throw new Exception("OptiScaler.dll not found in " + name);
    }

    static string Unpacked(string dir) =>
        dir != null && Directory.Exists(dir)
            ? Directory.EnumerateFiles(dir, "OptiScaler.dll", SearchOption.AllDirectories).Select(Path.GetDirectoryName).FirstOrDefault()
            : null;

    /// A .zip by .NET; a .7z by 7-Zip, else WinRAR, else Windows' tar.
    static void Unpack(string file, string into)
    {
        if (file.EndsWith(".zip", StringComparison.OrdinalIgnoreCase)) { ZipFile.ExtractToDirectory(file, into); return; }
        string pf = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles);
        string pf86 = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86);
        var tools = new (string exe, string args)[]
        {
            (Path.Combine(pf, "7-Zip", "7z.exe"), $"x -y \"-o{into}\" \"{file}\""),
            (Path.Combine(pf86, "7-Zip", "7z.exe"), $"x -y \"-o{into}\" \"{file}\""),
            (Path.Combine(pf, "WinRAR", "WinRAR.exe"), $"x -ibck -y \"{file}\" \"{into}\\\""),
            (Path.Combine(Environment.SystemDirectory, "tar.exe"), $"-xf \"{file}\" -C \"{into}\""),
        };
        foreach (var (exe, args) in tools)
        {
            if (!File.Exists(exe)) continue;
            using var p = Process.Start(new ProcessStartInfo(exe, args) { CreateNoWindow = true, UseShellExecute = false });
            p.WaitForExit();
            if (Unpacked(into) != null) return;
        }
        throw new Exception("cannot open .7z: install 7-Zip (or WinRAR)");
    }
}
