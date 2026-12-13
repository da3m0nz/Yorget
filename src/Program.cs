using System;
using System.Net;
using System.Windows.Forms;

namespace Yorget
{
    static class Program
    {
        [STAThread]
        static void Main()
        {
            // TLS 1.2 / 1.3 for downloads on .NET Framework 4.8
            ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12 | (SecurityProtocolType)12288;
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            Application.ThreadException += (s, e) =>
                MessageBox.Show(e.Exception.Message, "Yorget", MessageBoxButtons.OK, MessageBoxIcon.Error);
            Application.Run(new MainForm());
        }
    }
}
