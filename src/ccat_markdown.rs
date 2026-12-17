const MY_COLOR: u64 = 0x22223Bffffffu64;
const CARD_LEN: usize = 50;

#[derive(Clone, Copy)]
pub struct MdMapping {
    pub md_start: &'static str,
    pub md_end: &'static str,
    pub html_start: &'static str,
    pub html_end: &'static str,
    pub ansi_start: &'static str,
    pub ansi_end: &'static str,
}

static MD_MAP: &[MdMapping] = &[
    MdMapping { md_start: "# ",      md_end: "",   html_start: "<h1>",     html_end: "</h1>",     ansi_start: "\x1b[1;37m", ansi_end: "\x1b[0m" },
    MdMapping { md_start: "## ",     md_end: "",   html_start: "<h2>",     html_end: "</h2>",     ansi_start: "\x1b[1;36m", ansi_end: "\x1b[0m" },
    MdMapping { md_start: "### ",    md_end: "",   html_start: "<h3>",     html_end: "</h3>",     ansi_start: "\x1b[1;35m", ansi_end: "\x1b[0m" },
    MdMapping { md_start: "#### ",   md_end: "",   html_start: "<h4>",     html_end: "</h4>",     ansi_start: "\x1b[1;34m", ansi_end: "\x1b[0m" },
    MdMapping { md_start: "##### ",  md_end: "",   html_start: "<h5>",     html_end: "</h5>",     ansi_start: "\x1b[1;33m", ansi_end: "\x1b[0m" },
    MdMapping { md_start: "###### ", md_end: "",   html_start: "<h6>",     html_end: "</h6>",     ansi_start: "\x1b[1;32m", ansi_end: "\x1b[0m" },
    MdMapping { md_start: "**",      md_end: "**", html_start: "<strong>", html_end: "</strong>", ansi_start: "\x1b[1m",    ansi_end: "\x1b[0m" },
    MdMapping { md_start: "__",      md_end: "__", html_start: "<strong>", html_end: "</strong>", ansi_start: "\x1b[1m",    ansi_end: "\x1b[0m" },
    MdMapping { md_start: "*",       md_end: "*",  html_start: "<em>",     html_end: "</em>",     ansi_start: "\x1b[3m",    ansi_end: "\x1b[0m" },
    MdMapping { md_start: "_",       md_end: "_",  html_start: "<em>",     html_end: "</em>",     ansi_start: "\x1b[3m",    ansi_end: "\x1b[0m" },
    MdMapping { md_start: "~~",      md_end: "~~", html_start: "<del>",    html_end: "</del>",    ansi_start: "\x1b[9m",    ansi_end: "\x1b[0m" },
    MdMapping { md_start: "`",       md_end: "`",  html_start: "<code>",   html_end: "</code>",   ansi_start: "\x1b[7m",    ansi_end: "\x1b[0m" },
];

fn log(message: &str) {
    println!("{}", message);
}

fn pp(res: &mut String, input: String) {
    res.push_str(&input);
}

fn pri(res: &mut String, col: u64, text: &str) {
    let bg_r = ((col >> 40) & 0xFF) as u8;
    let bg_g = ((col >> 32) & 0xFF) as u8;
    let bg_b = ((col >> 24) & 0xFF) as u8;
    let fg_r = ((col >> 16) & 0xFF) as u8;
    let fg_g = ((col >> 8)  & 0xFF) as u8;
    let fg_b = (col         & 0xFF) as u8;
    pp(res, format!("\x1b[38;2;{};{};{}m", fg_r, fg_g, fg_b));
    pp(res, format!("\x1b[48;2;{};{};{}m", bg_r, bg_g, bg_b));
    pp(res, format!("{}", text));
    pp(res, format!("\x1b[0m"));
}

fn draw_line(res: &mut String) {
    let first = format!("     {} ", "=".repeat(CARD_LEN));
    res.push_str(&first);
}

fn print_head(res: &mut String) {
    #[allow(non_snake_case)]
    let LL: String = String::from("\n");
    #[allow(non_snake_case)]
    let SS: String = String::from("     ");
    #[allow(non_snake_case)]
    let QQ: String = String::from(" | ");
    pp(res, SS.clone());
    pri(res, MY_COLOR, &format!("{: <50}", " "));
    pp(res, QQ.clone());
    pri(res, MY_COLOR, &format!("{: <50}", " "));
    pp(res, QQ);
    pri(res, MY_COLOR, &format!("{: <50}", " "));
    pp(res, LL.clone());
    draw_line(res);
    pp(res, LL);
}

fn process_table_ansi(res: &mut String, lines: &[&str]) {
    print_head(res);
    for (_idx, line) in lines.iter().enumerate() {
        if line.starts_with('|') && line.contains("---") {
            continue;
        }
        let cells: Vec<&str> = line.split('|').collect();
        for index in 1..cells.len() {
            pri(res, MY_COLOR, &format!("{: <50}", process_inline(cells[index], true)));
            res.push_str(" | ");
        }
        res.push_str("\n");
    }
    draw_line(res);
    res.push_str("\n");
}

fn process_inline(text: &str, use_ansi: bool) -> String {
    let mut result = text.to_string();
    for m in MD_MAP {
        if !m.md_end.is_empty() {
            let placeholder = format!("{}{}{}", m.md_start, "{}", m.md_end);
            let replacement = if use_ansi {
                format!("{}{}{}", m.ansi_start, "{}", m.ansi_end)
            } else {
                format!("{}{}{}", m.html_start, "{}", m.html_end)
            };
            result = result.replace(&placeholder, &replacement);
        }
    }
    result
}

fn process_heading(line: &str, use_ansi: bool) -> Option<String> {
    for m in MD_MAP {
        if line.starts_with(m.md_start) && m.md_end.is_empty() {
            let content = line.trim_start_matches(m.md_start).trim();
            let processed = process_inline(content, use_ansi);
            if use_ansi {
                return Some(format!(
                    "\x1b[48;2;0;0;0m\x1b[38;2;255;255;255m{}\x1b[0m",
                    processed
                ));
            } else {
                return Some(format!("{}{}{}", m.html_start, processed, m.html_end));
            }
        }
    }
    None
}

fn is_list_item(line: &str) -> Option<(usize, bool, String)> {
    log(&format!("Checking for list item: '{}'", line));
    let trimmed = line.trim_start();
    let indent = line.len() - trimmed.len();
    if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
        let content = trimmed[2..].trim().to_string();
        log(&format!("Unordered list item found: '{}'", content));
        return Some((indent, false, content));
    }
    if let Some(dot_pos) = trimmed.find(". ") {
        if dot_pos > 0 && trimmed[0..dot_pos].chars().all(|c| c.is_numeric()) {
            let content = trimmed[dot_pos + 2..].trim().to_string();
            log(&format!("Ordered list item found: '{}'", content));
            return Some((indent, true, content));
        }
    }
    None
}

fn is_horizontal_rule(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.len() < 3 {
        return false;
    }
    (trimmed.starts_with("---") && trimmed.chars().all(|c| c == '-' || c.is_whitespace())) ||
    (trimmed.starts_with("***") && trimmed.chars().all(|c| c == '*' || c.is_whitespace())) ||
    (trimmed.starts_with("___") && trimmed.chars().all(|c| c == '_' || c.is_whitespace()))
}

fn process_table(lines: &[&str]) -> String {
    log(&format!("Processing table with {} rows", lines.len()));
    let mut html = String::from("<table style=\"border-collapse: collapse; border: 1px solid #ccc; margin: 1em 0;\">\n");
    for (i, line) in lines.iter().enumerate() {
        if !line.trim().starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line.split('|')
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim())
            .collect();
        if cells.is_empty() {
            continue;
        }
        if i == 0 || line.contains("---") {
            html.push_str("<thead><tr>");
            for cell in &cells {
                html.push_str(&format!("<th style=\"border: 1px solid #ccc; padding: 10px; text-align: left;\">{}</th>", process_inline(cell, false)));
            }
            html.push_str("</tr></thead>\n");
        } else {
            html.push_str("<tr>");
            for cell in &cells {
                html.push_str(&format!("<td style=\"border: 1px solid #ccc; padding: 10px;\">{}</td>", process_inline(cell, false)));
            }
            html.push_str("</tr>\n");
        }
    }
    html.push_str("</table>\n");
    html
}

fn process_code_block(lines: &[&str], start_idx: &mut usize) -> String {
    log("Code block detected");
    let mut html = String::from("<pre><code>");
    *start_idx += 1;
    while *start_idx < lines.len() && !lines[*start_idx].starts_with("```") {
        html.push_str(lines[*start_idx]);
        html.push('\n');
        *start_idx += 1;
    }
    html.push_str("</code></pre>\n");
    *start_idx += 1;
    html
}

fn process_list(lines: &[&str], start_idx: &mut usize) -> String {
    log("Starting new list");
    let mut html = String::from("<ul>\n");
    while *start_idx < lines.len() {
        if let Some((_, _, content)) = is_list_item(lines[*start_idx]) {
            html.push_str(&format!("  <li>{}</li>\n", process_inline(&content, false)));
            *start_idx += 1;
        } else if lines[*start_idx].trim().is_empty() {
            *start_idx += 1;
        } else {
            break;
        }
    }
    html.push_str("</ul>\n");
    html
}

fn md_to_ansi(md_content: &str) -> String {
    let mut output = String::new();
    let lines: Vec<&str> = md_content.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim().starts_with('|') && i + 1 < lines.len() && lines[i + 1].contains("---") {
            let mut table_lines = Vec::new();
            while i < lines.len() && lines[i].trim().starts_with('|') {
                table_lines.push(lines[i]);
                i += 1;
            }
            process_table_ansi(&mut output, &table_lines);
            continue;
        }
        if let Some(h) = process_heading(line, true) {
            output.push_str(&h);
            output.push('\n');
            i += 1;
            continue;
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
            let content = trimmed[2..].trim();
            output.push_str(&format!("  • {}\n", process_inline(content, true)));
            i += 1;
            continue;
        }
        let processed = process_inline(line, true);
        if !processed.trim().is_empty() {
            output.push_str(&processed);
            output.push('\n');
        } else if line.trim().is_empty() {
            output.push('\n');
        }
        i += 1;
    }
    output
}

fn md_to_html(md_content: &str) -> String {
    log("Starting Markdown to HTML conversion");
    let mut html = String::from(r#"
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>Markdown Preview</title>
    <style>
        body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif; max-width: 980px; margin: 40px auto; padding: 0 20px; line-height: 1.7; }
        h1, h2, h3 { border-bottom: 1px solid #ddd; padding-bottom: 0.3em; }
        ul, ol { padding-left: 2em; }
        li { margin: 0.35em 0; }
        table { border-collapse: collapse; margin: 1em 0; }
        th, td { border: 1px solid #ccc; padding: 10px; }
        pre { background: #f6f8fa; padding: 16px; overflow: auto; border-radius: 6px; }
        code { background: #f6f8fa; padding: 0.2em 0.4em; border-radius: 3px; }
        hr { border: 0; border-top: 3px double #333; margin: 2em 0; }
    </style>
</head>
<body class="markdown-body">
"#);
    let lines: Vec<&str> = md_content.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if is_horizontal_rule(line) {
            html.push_str("<hr>\n");
            i += 1;
            continue;
        }
        if let Some(heading) = process_heading(line, false) {
            html.push_str(&heading);
            html.push('\n');
            i += 1;
            continue;
        }
        if is_list_item(line).is_some() {
            let list_html = process_list(&lines, &mut i);
            html.push_str(&list_html);
            continue;
        }
        if line.trim().starts_with('|') && i + 1 < lines.len() && lines[i + 1].contains("---") {
            let mut table_lines = Vec::new();
            while i < lines.len() && lines[i].trim().starts_with('|') {
                table_lines.push(lines[i]);
                i += 1;
            }
            html.push_str(&process_table(&table_lines));
            continue;
        }
        if line.starts_with("```") {
            let code_html = process_code_block(&lines, &mut i);
            html.push_str(&code_html);
            continue;
        }
        let processed = process_inline(line, false);
        if !processed.trim().is_empty() {
            html.push_str(&processed);
            html.push('\n');
        } else if line.trim().is_empty() {
            html.push_str("<br>\n");
        }
        i += 1;
    }
    html.push_str("</body></html>");
    html
}

pub fn md_html_main(md_content: &str, output: &mut String) {
    let html = md_to_html(md_content);
    output.clear();
    output.push_str(&html);
}

pub fn md_ansi_main(md_content: &str, output: &mut String) {
    let ansi = md_to_ansi(md_content);
    output.clear();
    output.push_str(&ansi);
}

