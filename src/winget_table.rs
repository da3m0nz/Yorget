//! Parses winget's fixed-width tables (`winget search`, `winget list`).

/// Removes the progress frames winget redraws with `\r`, keeping the last one.
pub fn clean_line(line: &str) -> &str {
    let line = line.trim_end_matches(['\r', '\n']);
    match line.rfind('\r') {
        Some(i) if i + 1 < line.len() => line[i + 1..].trim_end(),
        _ => line.trim_end(),
    }
}

/// Returns the rows as cells: [Name, Id, Version, ...].
pub fn parse(output: &str) -> Vec<Vec<String>> {
    let lines: Vec<&str> = output.split('\n').map(clean_line).collect();
    let Some(sep) = lines.iter().position(|l| {
        let t = l.trim();
        t.len() > 10 && t.chars().all(|c| c == '-' || c == '─')
    }) else {
        return Vec::new();
    };
    if sep == 0 {
        return Vec::new();
    }
    let header: Vec<char> = lines[sep - 1].chars().collect();

    // column starts = positions where a word begins after a space
    let mut starts = Vec::new();
    for i in 0..header.len() {
        if header[i] != ' ' && (i == 0 || header[i - 1] == ' ') {
            starts.push(i);
        }
    }
    if starts.len() < 2 {
        return Vec::new();
    }

    let mut rows = Vec::new();
    for l in &lines[sep + 1..] {
        if l.trim().is_empty() {
            continue;
        }
        let chars: Vec<char> = l.chars().collect();
        let cells: Vec<String> = (0..starts.len())
            .map(|c| {
                let a = starts[c];
                let b = if c + 1 < starts.len() { starts[c + 1] } else { chars.len() };
                if a < chars.len() {
                    chars[a..b.min(chars.len())].iter().collect::<String>().trim().to_string()
                } else {
                    String::new()
                }
            })
            .collect();
        if cells[1].is_empty() || cells[1].contains(' ') {
            continue;
        }
        rows.push(cells);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_search_output() {
        let out = "   - \r   \\ \rName                  Id                             Version     Source\n\
-----------------------------------------------------------------------------\n\
Google Chrome         Google.Chrome                  143.0.7499  winget\n\
Chrome Remote Desktop Google.ChromeRemoteDesktopHost 130.0       winget\n";
        let rows = parse(out);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0][0], "Google Chrome");
        assert_eq!(rows[0][1], "Google.Chrome");
        assert_eq!(rows[0][2], "143.0.7499");
        assert_eq!(rows[1][1], "Google.ChromeRemoteDesktopHost");
    }

    #[test]
    fn no_table() {
        assert!(parse("No package found matching input criteria.").is_empty());
    }

    #[test]
    fn clean_progress() {
        assert_eq!(clean_line("  ▒▒▒  10%\r  ██████ 100%\r"), "  ██████ 100%");
        assert_eq!(clean_line("Found Google Chrome\r\n"), "Found Google Chrome");
    }
}
