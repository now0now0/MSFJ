using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Net;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Web.Script.Serialization;

[assembly: AssemblyVersion("0.5.0.0")]
[assembly: AssemblyFileVersion("0.5.0.0")]

namespace MsfjPcl
{
    internal static class Program
    {
        private static int Main(string[] args)
        {
            string pack = null;
            string resultPath = null;
            string serverName = null;
            string server = null;
            bool restart = false;
            bool launch = false;
            int timeoutSeconds = 1800;
            for (int i = 0; i < args.Length; i++)
            {
                if (args[i] == "--pack" && i + 1 < args.Length) pack = args[++i];
                else if (args[i].StartsWith("--pack=", StringComparison.OrdinalIgnoreCase)) pack = args[i].Substring(7);
                else if (args[i] == "--name" && i + 1 < args.Length) serverName = args[++i];
                else if (args[i].StartsWith("--name=", StringComparison.OrdinalIgnoreCase)) serverName = args[i].Substring(7);
                else if (args[i] == "--restart") restart = true;
                else if (args[i] == "--launch") launch = true;
                else if (args[i] == "--server" && i + 1 < args.Length) server = args[++i];
                else if (args[i].StartsWith("--server=", StringComparison.OrdinalIgnoreCase)) server = args[i].Substring(9);
                else if (args[i] == "--server-name" && i + 1 < args.Length) serverName = args[++i];
                else if (args[i] == "--result" && i + 1 < args.Length) resultPath = args[++i];
                else if (args[i].StartsWith("--result=", StringComparison.OrdinalIgnoreCase)) resultPath = args[i].Substring(9);
                else if (args[i] == "--timeout" && i + 1 < args.Length)
                {
                    int parsedTimeout;
                    if (int.TryParse(args[++i], out parsedTimeout))
                        timeoutSeconds = Math.Max(60, Math.Min(7200, parsedTimeout));
                }
                else if (args[i].StartsWith("--timeout=", StringComparison.OrdinalIgnoreCase))
                {
                    int parsedTimeout;
                    if (int.TryParse(args[i].Substring(10), out parsedTimeout))
                        timeoutSeconds = Math.Max(60, Math.Min(7200, parsedTimeout));
                }
            }

            if (pack == null && launch)
            {
                string pclLaunch = FindPcl();
                if (pclLaunch == null)
                {
                    WriteResult(resultPath, "{\"ok\":false,\"message\":\"没有找到 PCL2，请先安装或设置 PCL_PATH\"}");
                    return 3;
                }
                if (restart) KillRunning();
                try
                {
                    Process.Start(new ProcessStartInfo(pclLaunch) { UseShellExecute = true, WorkingDirectory = Path.GetDirectoryName(pclLaunch) });
                    WriteResult(resultPath, "{\"ok\":true,\"message\":\"已打开 PCL2，可将地址粘贴到多人游戏\"}");
                    return 0;
                }
                catch (Exception ex)
                {
                    WriteResult(resultPath, "{\"ok\":false,\"message\":" + Quote(ex.Message) + "}");
                    return 4;
                }
            }

            if (pack == null || !File.Exists(pack))
            {
                WriteResult(resultPath, "{\"ok\":false,\"message\":\"整合包文件不存在\"}");
                return 2;
            }

            string pcl = FindPcl();
            if (pcl == null)
            {
                WriteResult(resultPath, "{\"ok\":false,\"message\":\"没有找到 PCL2，请先安装或设置 PCL_PATH\"}");
                return 3;
            }

            string packName = SafeName(string.IsNullOrEmpty(serverName) ? Path.GetFileNameWithoutExtension(pack) : serverName);
            string pclDir = Path.GetDirectoryName(pcl);
            try
            {
                if (restart) KillRunning();

                UpdateResult existing = TryUpdateExisting(pack, packName, pclDir);
                if (existing != null)
                {
                    bool serverAdded = false;
                    string serverWarning = "";
                    if (!string.IsNullOrEmpty(server))
                    {
                        try
                        {
                            ServerList.Add(pclDir, string.IsNullOrEmpty(serverName) ? packName : serverName, server);
                            serverAdded = true;
                        }
                        catch (Exception ex) { serverWarning = ex.Message; }
                    }
                    if (restart)
                    {
                        LaunchPcl(pcl, pclDir);
                    }
                    string message = string.Format("已更新 {0}：新增 {1} 个模组，更新 {2} 个，{3} 个已是最新",
                        packName, existing.Added, existing.Updated, existing.Unchanged);
                    if (!string.IsNullOrEmpty(server))
                        message += serverAdded ? "；已加入服务器列表" : "；服务器列表写入失败：" + serverWarning;
                    WriteResult(resultPath, "{\"ok\":true,\"message\":" + Quote(message) +
                        ",\"status\":\"updated\",\"server_ok\":" + (serverAdded ? "true" : "false") +
                        ",\"added\":" + existing.Added + ",\"updated\":" + existing.Updated + "}");
                    return 0;
                }

                string target = Path.Combine(pclDir, "modpack.mrpack");
                string backup = target + ".msfj-backup-" + Guid.NewGuid().ToString("N");
                bool hadTarget = File.Exists(target);
                if (hadTarget) File.Copy(target, backup, true);
                try
                {
                    WriteNamedPack(pack, target, packName);
                    InstallLogWatcher watcher = new InstallLogWatcher(pclDir);
                    LaunchPcl(pcl, pclDir);
                    InstallOutcome outcome = WaitForPclInstall(watcher, timeoutSeconds);
                    if (outcome.Status == "success")
                    {
                        // PCL normally deletes modpack.mrpack after success.
                        // Do it ourselves as a safety net, then drop our backup.
                        TryDelete(target);
                        TryDelete(backup);

                        bool serverAdded = false;
                        string serverWarning = "";
                        if (!string.IsNullOrEmpty(server))
                        {
                            try
                            {
                                ServerList.Add(pclDir, string.IsNullOrEmpty(serverName) ? packName : serverName, server);
                                serverAdded = true;
                            }
                            catch (Exception ex) { serverWarning = ex.Message; }
                        }
                        string message = "整合包安装完成：" + packName;
                        if (!string.IsNullOrEmpty(server))
                            message += serverAdded ? "；服务器已加入多人列表" : "；服务器列表写入失败：" + serverWarning;
                        WriteResult(resultPath, "{\"ok\":true,\"status\":\"installed\",\"message\":" + Quote(message) +
                            ",\"pcl\":" + Quote(pcl) + ",\"server_ok\":" + (serverAdded ? "true" : "false") + "}");
                        return 0;
                    }

                    // Failure/cancel/timeout: remove our pack and restore the
                    // previous modpack.mrpack if there was one.
                    TryDelete(target);
                    if (hadTarget && File.Exists(backup)) File.Copy(backup, target, true);
                    TryDelete(backup);
                    string failure = outcome.Message;
                    WriteResult(resultPath, "{\"ok\":false,\"status\":" + Quote(outcome.Status) + ",\"message\":" + Quote(failure) + "}");
                    return 5;
                }
                catch
                {
                    TryDelete(target);
                    try { if (hadTarget && File.Exists(backup)) File.Copy(backup, target, true); } catch { }
                    TryDelete(backup);
                    throw;
                }
            }
            catch (Exception ex)
            {
                WriteResult(resultPath, "{\"ok\":false,\"message\":" + Quote(ex.Message) + "}");
                return 4;
            }
        }

        private sealed class UpdateResult
        {
            public int Added;
            public int Updated;
            public int Unchanged;
        }

        private static UpdateResult TryUpdateExisting(string pack, string packName, string pclDir)
        {
            string mcDir = FindMinecraftDir(pclDir);
            if (mcDir == null) return null;
            string versionDir = Path.Combine(Path.Combine(mcDir, "versions"), packName);
            if (!Directory.Exists(versionDir)) return null;

            string modsDir = Path.Combine(versionDir, "mods");
            Directory.CreateDirectory(modsDir);

            UpdateResult result = new UpdateResult();
            using (ZipArchive zip = ZipFile.OpenRead(pack))
            {
                ZipArchiveEntry indexEntry = zip.GetEntry("modrinth.index.json");
                if (indexEntry == null) throw new Exception("整合包缺少 modrinth.index.json");
                string indexJson;
                using (StreamReader reader = new StreamReader(indexEntry.Open(), Encoding.UTF8))
                    indexJson = reader.ReadToEnd();

                JavaScriptSerializer serializer = new JavaScriptSerializer();
                Dictionary<string, object> root = serializer.DeserializeObject(indexJson) as Dictionary<string, object>;
                if (root == null) throw new Exception("无法解析整合包清单");
                object filesObj;
                if (root.TryGetValue("files", out filesObj) && filesObj is object[])
                {
                    foreach (object item in (object[])filesObj)
                    {
                        Dictionary<string, object> file = item as Dictionary<string, object>;
                        if (file == null) continue;
                        string path = Convert.ToString(Get(file, "path"));
                        if (string.IsNullOrEmpty(path) || !path.StartsWith("mods/", StringComparison.OrdinalIgnoreCase)) continue;
                        string target = SafeTarget(versionDir, path);
                        if (target == null) continue;
                        string sha1 = "";
                        object hashesObj;
                        if (file.TryGetValue("hashes", out hashesObj))
                        {
                            Dictionary<string, object> hashes = hashesObj as Dictionary<string, object>;
                            if (hashes != null) sha1 = Convert.ToString(Get(hashes, "sha1"));
                        }
                        string url = "";
                        object downloadsObj;
                        if (file.TryGetValue("downloads", out downloadsObj) && downloadsObj is object[])
                        {
                            object[] downloads = (object[])downloadsObj;
                            if (downloads.Length > 0) url = Convert.ToString(downloads[0]);
                        }
                        if (url.Length == 0) continue;

                        Directory.CreateDirectory(Path.GetDirectoryName(target));
                        bool exists = File.Exists(target);
                        if (exists && sha1.Length > 0 && string.Equals(Sha1(target), sha1, StringComparison.OrdinalIgnoreCase))
                        {
                            result.Unchanged++;
                            continue;
                        }
                        string temp = target + ".msfj-tmp";
                        try
                        {
                            TryDelete(temp);
                            Download(url, temp);
                            if (string.Equals(Sha1(temp), sha1, StringComparison.OrdinalIgnoreCase) == false && sha1.Length > 0)
                                throw new Exception("模组校验失败：" + Path.GetFileName(target));
                            if (File.Exists(target)) File.Delete(target);
                            File.Move(temp, target);
                            if (exists) result.Updated++; else result.Added++;
                        }
                        finally { TryDelete(temp); }
                    }
                }

                foreach (ZipArchiveEntry entry in zip.Entries)
                {
                    if (!entry.FullName.StartsWith("overrides/mods/", StringComparison.OrdinalIgnoreCase)) continue;
                    if (entry.FullName.EndsWith("/")) continue;
                    string relative = entry.FullName.Substring("overrides/".Length);
                    string target = SafeTarget(versionDir, relative);
                    if (target == null) continue;
                    Directory.CreateDirectory(Path.GetDirectoryName(target));
                    bool exists = File.Exists(target);
                    string temp = target + ".msfj-tmp";
                    try
                    {
                        using (Stream input = entry.Open())
                        using (FileStream output = File.Create(temp))
                            input.CopyTo(output);
                        if (File.Exists(target)) File.Delete(target);
                        File.Move(temp, target);
                        if (exists) result.Updated++; else result.Added++;
                    }
                    finally { TryDelete(temp); }
                }
            }
            return result;
        }

        private static void WriteNamedPack(string source, string target, string packName)
        {
            string temp = target + ".tmp";
            try
            {
                using (ZipArchive input = ZipFile.OpenRead(source))
                using (ZipArchive output = ZipFile.Open(temp, ZipArchiveMode.Create))
                {
                    foreach (ZipArchiveEntry entry in input.Entries)
                    {
                        ZipArchiveEntry created = output.CreateEntry(entry.FullName, CompressionLevel.Optimal);
                        using (Stream src = entry.Open())
                        using (Stream dst = created.Open())
                        {
                            if (entry.FullName.Equals("modrinth.index.json", StringComparison.OrdinalIgnoreCase))
                            {
                                using (StreamReader reader = new StreamReader(src, Encoding.UTF8))
                                {
                                    string json = reader.ReadToEnd();
                                    json = Regex.Replace(json, "\"name\"\\s*:\\s*\"[^\"]*\"", "\"name\":\"" + JsonEscape(packName) + "\"", RegexOptions.IgnoreCase);
                                    byte[] bytes = Encoding.UTF8.GetBytes(json);
                                    dst.Write(bytes, 0, bytes.Length);
                                }
                            }
                            else src.CopyTo(dst);
                        }
                    }
                }
                if (File.Exists(target)) File.Delete(target);
                File.Move(temp, target);
            }
            finally
            {
                TryDelete(temp);
            }
        }

        private static string FindMinecraftDir(string pclDir)
        {
            string[] candidates = new string[]
            {
                Path.Combine(pclDir, ".minecraft"),
                Path.Combine(Path.GetDirectoryName(pclDir), ".minecraft")
            };
            foreach (string dir in candidates)
            {
                if (!string.IsNullOrEmpty(dir) && Directory.Exists(Path.Combine(dir, "versions"))) return dir;
            }
            return null;
        }

        private static string SafeTarget(string root, string relative)
        {
            string target = Path.GetFullPath(Path.Combine(root, relative.Replace('/', '\\')));
            string fullRoot = Path.GetFullPath(root) + Path.DirectorySeparatorChar;
            return target.StartsWith(fullRoot, StringComparison.OrdinalIgnoreCase) ? target : null;
        }

        private static string SafeName(string name)
        {
            if (string.IsNullOrEmpty(name)) name = "MSFJ-整合包";
            foreach (char c in Path.GetInvalidFileNameChars()) name = name.Replace(c, '-');
            name = name.Trim().TrimEnd('.');
            return name.Length == 0 ? "MSFJ-整合包" : name;
        }

        private static object Get(Dictionary<string, object> dict, string key)
        {
            object value;
            return dict != null && dict.TryGetValue(key, out value) ? value : null;
        }

        private static string Sha1(string path)
        {
            using (SHA1 sha = SHA1.Create())
            using (FileStream stream = File.OpenRead(path))
                return BitConverter.ToString(sha.ComputeHash(stream)).Replace("-", "").ToLowerInvariant();
        }

        private static void Download(string url, string target)
        {
            using (WebClient client = new WebClient())
            {
                client.Headers[HttpRequestHeader.UserAgent] = "MSFJ-PclInstallHelper/0.5";
                client.DownloadFile(url, target);
            }
        }

        private static void TryDelete(string path)
        {
            try { if (!string.IsNullOrEmpty(path) && File.Exists(path)) File.Delete(path); } catch { }
        }

        private static void LaunchPcl(string pcl, string pclDir)
        {
            Process.Start(new ProcessStartInfo(pcl) { UseShellExecute = true, WorkingDirectory = pclDir });
        }

        private static void WriteResult(string path, string json)
        {
            try
            {
                string target = path;
                if (string.IsNullOrEmpty(target))
                    target = Path.Combine(Path.GetTempPath(), "msfj-pcl-result.json");
                File.WriteAllText(target, json, new UTF8Encoding(false));
            }
            catch { }
        }

        private static string FindPcl()
        {
            string env = Environment.GetEnvironmentVariable("PCL_PATH");
            if (!string.IsNullOrEmpty(env))
            {
                if (File.Exists(env)) return env;
                if (Directory.Exists(env))
                {
                    string f = Path.Combine(env, "Plain Craft Launcher 2.exe");
                    if (File.Exists(f)) return f;
                }
            }

            try
            {
                foreach (Process p in Process.GetProcesses())
                {
                    try
                    {
                        string name = p.ProcessName ?? "";
                        if (name.IndexOf("Plain Craft Launcher", StringComparison.OrdinalIgnoreCase) >= 0 ||
                            name.Equals("PCL", StringComparison.OrdinalIgnoreCase))
                        {
                            string f = p.MainModule.FileName;
                            if (File.Exists(f)) return f;
                        }
                    }
                    catch { }
                    finally { p.Dispose(); }
                }
            }
            catch { }

            string exeDir = AppDomain.CurrentDomain.BaseDirectory;
            string[] roots = new string[]
            {
                exeDir,
                Path.GetFullPath(Path.Combine(exeDir, "..")),
                Path.GetFullPath(Path.Combine(exeDir, "..", "..")),
                Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory),
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "Downloads"),
                Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86),
                Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs")
            };
            string[] names = new string[] { "Plain Craft Launcher 2.exe", "PCL.exe", "PCL2.exe" };
            foreach (string root in roots)
            {
                if (string.IsNullOrEmpty(root)) continue;
                foreach (string name in names)
                {
                    string f = Path.Combine(root, name);
                    if (File.Exists(f)) return f;
                }
                foreach (string dir in new string[] { "PCL2", "PCL", "Plain Craft Launcher 2" })
                {
                    foreach (string name in names)
                    {
                        string f = Path.Combine(root, dir, name);
                        if (File.Exists(f)) return f;
                    }
                }
            }
            return null;
        }

        private static void KillRunning()
        {
            foreach (Process p in Process.GetProcesses())
            {
                try
                {
                    string name = p.ProcessName ?? "";
                    if (name.IndexOf("Plain Craft Launcher", StringComparison.OrdinalIgnoreCase) >= 0 ||
                        name.Equals("PCL", StringComparison.OrdinalIgnoreCase))
                    {
                        // Ask PCL to close normally first. This avoids killing it
                        // in the middle of a settings/log write.
                        if (!p.HasExited)
                        {
                            try { p.CloseMainWindow(); } catch { }
                            if (!p.WaitForExit(3000))
                            {
                                p.Kill();
                                p.WaitForExit(5000);
                            }
                        }
                    }
                }
                catch { }
                finally { p.Dispose(); }
            }
            System.Threading.Thread.Sleep(800);
        }

        private sealed class InstallOutcome
        {
            public string Status;
            public string Message;
            public InstallOutcome(string status, string message) { Status = status; Message = message; }
        }

        private sealed class InstallLogWatcher
        {
            private readonly string pclDir;
            private string lastPath = "";
            private long offset = 0;
            private readonly StringBuilder seen = new StringBuilder();

            public InstallLogWatcher(string pclDir)
            {
                this.pclDir = pclDir;
                string path = NewestLogPath();
                if (!string.IsNullOrEmpty(path))
                {
                    lastPath = path;
                    try { offset = new FileInfo(path).Length; } catch { offset = 0; }
                }
            }

            private string NewestLogPath()
            {
                try
                {
                    string dir = Path.Combine(pclDir, "PCL");
                    if (!Directory.Exists(dir)) return "";
                    FileInfo newest = null;
                    foreach (string f in Directory.GetFiles(dir, "Log*.txt"))
                    {
                        FileInfo fi = new FileInfo(f);
                        if (newest == null || fi.LastWriteTime > newest.LastWriteTime) newest = fi;
                    }
                    return newest == null ? "" : newest.FullName;
                }
                catch { return ""; }
            }

            public string ReadNew()
            {
                string path = NewestLogPath();
                if (string.IsNullOrEmpty(path)) return "";
                if (path != lastPath)
                {
                    lastPath = path;
                    offset = 0;
                }
                try
                {
                    using (FileStream fs = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite))
                    {
                        if (fs.Length < offset) offset = 0;
                        fs.Position = offset;
                        using (StreamReader sr = new StreamReader(fs, Encoding.UTF8))
                        {
                            string text = sr.ReadToEnd();
                            offset = fs.Position;
                            if (text.Length == 0) return "";
                            // PCL may emit ANSI colour codes in console logs.
                            text = Regex.Replace(text, @"\x1B\[[0-9;]*[A-Za-z]", "");
                            seen.Append(text);
                            return text;
                        }
                    }
                }
                catch { return ""; }
            }

            public string Seen { get { return seen.ToString(); } }
        }

        private static string LogLine(string text, string marker)
        {
            foreach (string raw in text.Split(new char[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries))
            {
                if (raw.IndexOf(marker, StringComparison.Ordinal) >= 0) return raw.Trim();
            }
            return marker;
        }

        private static InstallOutcome WaitForPclInstall(InstallLogWatcher watcher, int timeoutSeconds)
        {
            DateTime deadline = DateTime.Now.AddSeconds(timeoutSeconds);
            string last = "PCL2 正在准备安装整合包…";
            while (DateTime.Now < deadline)
            {
                System.Threading.Thread.Sleep(700);
                watcher.ReadNew();
                string all = watcher.Seen;
                if (all.Length == 0) continue;
                if (all.Contains("自动安装整合包成功"))
                    return new InstallOutcome("success", LogLine(all, "自动安装整合包成功"));
                if (all.Contains("自动安装整合包已取消"))
                    return new InstallOutcome("cancelled", "PCL2 已取消整合包安装（" + LogLine(all, "自动安装整合包已取消") + "）");
                if (all.Contains("自动安装整合包失败"))
                    return new InstallOutcome("failed", "PCL2 报告整合包安装失败：" + LogLine(all, "自动安装整合包失败"));
                if (all.Contains("不再提供 MC 下载功能") || all.Contains("不再提供MC下载功能"))
                    return new InstallOutcome("failed", "PCL2 当前版本已移除整合包下载功能，请改用 2.13.1.1 或支持下载的版本");
                if (all.Contains("自动安装整合包已开始"))
                    last = "PCL2 正在下载并安装整合包，请保持窗口打开…";
                else if (all.Contains("需自动安装整合包"))
                    last = "PCL2 已识别整合包，正在准备安装…";
            }
            return new InstallOutcome("timeout", "等待 PCL2 安装完成超时（" + timeoutSeconds + " 秒）。" + last + " 请检查 PCL2 窗口，重试前可在 PCL2 中手动继续安装。");
        }

        private static string Quote(string s)
        {
            if (s == null) return "\"\"";
            StringBuilder sb = new StringBuilder("\"");
            foreach (char c in s)
            {
                if (c == '"' || c == '\\') sb.Append('\\').Append(c);
                else if (c == '\n') sb.Append("\\n");
                else if (c == '\r') sb.Append("\\r");
                else sb.Append(c);
            }
            return sb.Append('"').ToString();
        }

        private static string JsonEscape(string s)
        {
            return s.Replace("\\", "\\\\").Replace("\"", "\\\"");
        }
    }
}
