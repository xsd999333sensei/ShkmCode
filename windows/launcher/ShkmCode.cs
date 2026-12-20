using System;
using System.Diagnostics;
using System.IO;
using System.Net.Sockets;
using System.Text;
using System.Threading;

class ShkmCodeLauncher
{
    static string QuoteArg(string a)
    {
        if (string.IsNullOrEmpty(a)) return "\"\"";
        if (a.IndexOfAny(new[] { ' ', '\t', '"' }) < 0) return a;
        return "\"" + a.Replace("\"", "\\\"") + "\"";
    }

    static int RunHidden(string exe, string args, string workDir, int timeoutMs)
    {
        try
        {
            var psi = new ProcessStartInfo(exe, args)
            {
                WorkingDirectory = workDir,
                UseShellExecute = false,
                CreateNoWindow = true,
                WindowStyle = ProcessWindowStyle.Hidden
            };
            var p = Process.Start(psi);
            if (p == null) return -1;
            p.WaitForExit(timeoutMs);
            return p.HasExited ? p.ExitCode : -1;
        }
        catch { return -1; }
    }

    static Process StartHidden(string exe, string args, string workDir)
    {
        var psi = new ProcessStartInfo(exe, args)
        {
            WorkingDirectory = workDir,
            UseShellExecute = false,
            CreateNoWindow = true,
            WindowStyle = ProcessWindowStyle.Hidden
        };
        return Process.Start(psi);
    }

    static int Main(string[] args)
    {
        string dir = AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\');
        string localApp = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        string logDir = Path.Combine(localApp, "ShkmCode");
        try { Directory.CreateDirectory(logDir); } catch { }
        string node = Path.Combine(dir, @"dsh-app\resources\runtime\primary-runtime\dependencies\node\bin\node.exe");
        string bridge = Path.Combine(dir, @"bridge\server.js");
        string ensure = Path.Combine(dir, @"bridge\ensure-config.js");
        string piCli = Path.Combine(dir, @"pi-runtime\pi-coding-agent\dist\bundle\cli.js");
        string dsh = Path.Combine(dir, @"dsh-app\DeepSeek Harness.exe");

        Environment.SetEnvironmentVariable("SHKMCODE_APP_DIR", dir);
        Environment.SetEnvironmentVariable("SHKMCODE_PI_KEY", "shkmcode-pi");
        Environment.SetEnvironmentVariable("SHKMCODE_NODE", node);
        Environment.SetEnvironmentVariable("SHKMCODE_PI_CLI", piCli);
        Environment.SetEnvironmentVariable("SHKMCODE_LOG_DIR", logDir);
        Environment.SetEnvironmentVariable("PI_CODING_AGENT_SESSION_DIR", Path.Combine(logDir, "pi-sessions"));

        if (!File.Exists(node) || !File.Exists(bridge) || !File.Exists(dsh))
        {
            try { System.Windows.Forms.MessageBox.Show("ShkmCode 安装文件不完整：\n" + dir, "ShkmCode"); } catch { }
            return 1;
        }

        RunHidden(node, "\"" + ensure + "\"", dir, 15000);
        Process bridgeProc = null;
        try { bridgeProc = StartHidden(node, "\"" + bridge + "\"", dir); } catch { }

        for (int i = 0; i < 60; i++)
        {
            try
            {
                using (var client = new TcpClient())
                {
                    var ar = client.BeginConnect("127.0.0.1", 17321, null, null);
                    if (ar.AsyncWaitHandle.WaitOne(120) && client.Connected)
                    {
                        client.EndConnect(ar);
                        break;
                    }
                }
            }
            catch { }
            Thread.Sleep(100);
        }

        var sb = new StringBuilder();
        foreach (var a in args) { if (sb.Length > 0) sb.Append(' '); sb.Append(QuoteArg(a)); }
        var dshPsi = new ProcessStartInfo(dsh, sb.ToString())
        {
            WorkingDirectory = dir,
            UseShellExecute = false
        };
        Process dshProc = null;
        try { dshProc = Process.Start(dshPsi); }
        catch (Exception ex)
        {
            try { System.Windows.Forms.MessageBox.Show("无法启动 DeepSeek Harness：\n" + ex.Message, "ShkmCode"); } catch { }
            return 1;
        }
        if (dshProc != null) dshProc.WaitForExit();
        try
        {
            if (bridgeProc != null && !bridgeProc.HasExited)
            {
                var kill = new ProcessStartInfo("taskkill", "/PID " + bridgeProc.Id + " /T /F")
                { UseShellExecute = false, CreateNoWindow = true };
                var kp = Process.Start(kill);
                if (kp != null) kp.WaitForExit(2000);
            }
        }
        catch { }
        return 0;
    }
}
