using System;
using System.Collections.Generic;
using System.Linq;

namespace Yorget
{
    /// <summary>Parses winget's fixed-width tables (Name / Id / Version / ...).</summary>
    public static class WingetTable
    {
        public static List<string[]> Parse(string output)
        {
            var rows = new List<string[]>();
            if (string.IsNullOrEmpty(output)) return rows;
            var lines = output.Replace("\r\n", "\n").Split('\n').Select(InstallEngine.Clean).ToList();
            int sep = lines.FindIndex(l => l.Length > 10 && l.Trim().All(c => c == '-'));
            if (sep < 1) return rows;
            var header = lines[sep - 1];

            // column starts = positions where a word starts after 1+ spaces
            var starts = new List<int>();
            for (int i = 0; i < header.Length; i++)
                if (header[i] != ' ' && (i == 0 || header[i - 1] == ' ')) starts.Add(i);
            if (starts.Count < 2) return rows;

            for (int k = sep + 1; k < lines.Count; k++)
            {
                var l = lines[k];
                if (string.IsNullOrWhiteSpace(l)) continue;
                var cells = new string[starts.Count];
                for (int c = 0; c < starts.Count; c++)
                {
                    int a = starts[c];
                    int b = c + 1 < starts.Count ? starts[c + 1] : l.Length;
                    cells[c] = a < l.Length ? l.Substring(a, Math.Min(b, l.Length) - a).Trim() : "";
                }
                if (cells[1].Length == 0 || cells[1].Contains(" ")) continue;
                rows.Add(cells);
            }
            return rows;
        }
    }
}
