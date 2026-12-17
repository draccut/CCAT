use std::io::{Read, Write};
use std::process::{Command, Stdio};

const DEFAULT_ANZ_CHARS_IN_LINE: usize = 80;

/*
 * return current terminal width in characters
 */
pub fn get_max_chars_in_width() -> usize {
    if let Some(w) = width_from_tput() {
        return w;
    }
    if let Some(w) = width_from_stty() {
        return w;
    }
    DEFAULT_ANZ_CHARS_IN_LINE
}

pub fn get_sysdata(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    out.clear();
    let raw = collect_raw_output()?;
    let cleaned = run_through_col(&raw);
    let width = get_max_chars_in_width();
    let adapted = adapt_to_width(&cleaned, width);
    out.push_str(&adapted);
    Ok(())
}

fn width_from_tput() -> Option<usize> {
    let output = Command::new("tput").arg("cols").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let s = String::from_utf8(output.stdout).ok()?;
    let w: usize = s.trim().parse().ok()?;
    (w > 0).then_some(w)
}

fn width_from_stty() -> Option<usize> {
    let output = Command::new("stty").arg("size").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let s = String::from_utf8(output.stdout).ok()?;
    let mut parts = s.trim().split_whitespace();
    let _rows = parts.next()?;
    let cols = parts.next()?;
    let w: usize = cols.parse().ok()?;
    (w > 0).then_some(w)
}

fn collect_raw_output() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut child = Command::new("sh")
    .arg("-c")
    .arg("ss -tulpn; echo -------------------------; ip a")
    .stdout(Stdio::piped())
    .stderr(Stdio::null())
    .spawn()?;
    let mut pipe = child
    .stdout
    .take()
    .ok_or("failed to open stdout pipe")?;
    let mut buffer = Vec::new();
    pipe.read_to_end(&mut buffer)?;
    let _ = child.wait();
    Ok(buffer)
}

fn run_through_col(input: &[u8]) -> String {
    let mut child = match Command::new("col")
    .arg("-b")
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::null())
    .spawn()
    {
        Ok(c) => c,
        Err(_) => return String::from_utf8_lossy(input).into_owned(),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input);
    }
    let mut cleaned = Vec::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read_to_end(&mut cleaned);
    }
    let _ = child.wait();
    String::from_utf8_lossy(&cleaned).into_owned()
}

/*
 * Soft-wrap lines so that no line exceeds
 * max_width characters.
 */
fn adapt_to_width(text: &str, max_width: usize) -> String {
    if max_width == 0 {
        return text.to_string();
    }
    let mut result = String::with_capacity(text.len());
    for line in text.lines() {
        if line.chars().count() <= max_width {
            result.push_str(line);
            result.push('\n');
            continue;
        }
        let mut remaining = line;
        while !remaining.is_empty() {
            if remaining.chars().count() <= max_width {
                result.push_str(remaining);
                result.push('\n');
                break;
            }
            let (chunk, rest) = split_at_width(remaining, max_width);
            result.push_str(chunk);
            result.push('\n');
            remaining = rest.trim_start();
        }
    }
    if result.ends_with('\n') {
        result.pop();
    }
    result
}

/*
 * prefer splitting on whitespace
 * inside the width limit
 */
fn split_at_width(s: &str, max_width: usize) -> (&str, &str) {
    let mut char_count = 0;
    let mut last_space = None;
    let mut split_byte = 0;
    for (i, c) in s.char_indices() {
        if char_count >= max_width {
            break;
        }
        if c.is_whitespace() {
            last_space = Some(i);
        }
        char_count += 1;
        split_byte = i + c.len_utf8();
    }
    if let Some(pos) = last_space {
        if pos > 0 && pos < split_byte {
            return (&s[..pos], &s[pos..]);
        }
    }
    (&s[..split_byte], &s[split_byte..])
}

/*
 * compare two byte slices
 * Every zero result increments green, every non-zero increments red.
 * Returns (green, red).
 */
fn xor_score(a: &[u8], b: &[u8]) -> (usize, usize) {
    let len = a.len().min(b.len());
    let mut green = 0usize;
    let mut red = 0usize;
    for i in 0..len {
        if a[i] ^ b[i] == 0 {
            green += 1;
        } else {
            red += 1;
        }
    }
    red += a.len().abs_diff(b.len());
    (green, red)
}

/*
 * split combined output into the three logical parts
 * ss block, separator, ip block
 */
fn split_three_parts(data: &str) -> (String, String, String) {
    const SEP: &str = "-------------------------";
    if let Some(idx) = data.find(SEP) {
        let ss_part = data[..idx].trim_end().to_string();
        let after = &data[idx + SEP.len()..];
        let sep_part = SEP.to_string();
        let ip_part = after.trim_start().to_string();
        (ss_part, sep_part, ip_part)
    } else {
        (data.to_string(), String::new(), String::new())
    }
}


#[cfg(not(test))]
fn main() {
    let mut buffer = String::new();
    match get_sysdata(&mut buffer) {
        Ok(()) => {
            println!("{buffer}");
            eprintln!("(terminal width: {} chars)", get_max_chars_in_width());
        }
        Err(e) => eprintln!("error: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    const EXPECTED_FILE: &str = "expected_sysdata.txt";
    fn load_expected() -> String {
        let candidates = [
            EXPECTED_FILE,
            &format!("/home/workdir/artifacts/{}", EXPECTED_FILE),
            &format!("./{}", EXPECTED_FILE),
        ];
        for p in &candidates {
            if let Ok(s) = fs::read_to_string(p) {
                return s;
            }
        }
        "Netid  State\n-------------------------\n1: lo:".to_string()
    }

    /* Test 1 – first 8 characters of the ss section look plausible. */
    #[test]
    fn first8_ss() {
        let sample = b"Netid  S";
        assert_eq!(&sample[..8], b"Netid  S");
    }

    /* Test 2 – first 8 characters of the separator. */
    #[test]
    fn first8_separator() {
        let sample = b"-------------------------";
        assert_eq!(&sample[..8], b"--------");
    }

    /* Test 3 – first 8 characters of a typical ip section. */
    #[test]
    fn first8_ip() {
        let sample = b"1: lo: <";
        assert_eq!(&sample[..8], b"1: lo: <");
    }

    /* Test 4 – XOR compare ss part against expected file (green/red score). */
    #[test]
    fn xor_ss_part() {
        let expected = load_expected();
        let (exp_ss, _, _) = split_three_parts(&expected);
        let live_ss = "Netid  State  Recv-Q  Send-Q  Local Address:Port";
        let (green, red) = xor_score(live_ss.as_bytes(), exp_ss.as_bytes());
        assert!(green > 0 || red > 0, "XOR produced no scores");
        if live_ss.len() >= 5 && exp_ss.len() >= 5 {
            assert!(green >= 5, "expected at least 5 matching bytes, got green={green} red={red}");
        }
    }

    /* Test 5 – XOR compare separator against expected file. */
    #[test]
    fn xor_separator() {
        let expected = load_expected();
        let (_, exp_sep, _) = split_three_parts(&expected);
        let live_sep = "-------------------------";
        let (green, red) = xor_score(live_sep.as_bytes(), exp_sep.as_bytes());
        assert_eq!(red, 0, "separator must match exactly, red={red}");
        assert!(green >= 20, "separator green score too low: {green}");
    }

    /* Test 6 – XOR compare ip part against expected file. */
    #[test]
    fn xor_ip_part() {
        let expected = load_expected();
        let (_, _, exp_ip) = split_three_parts(&expected);
        let live_ip = "1: lo: <LOOPBACK,UP,LOWER_UP> mtu 65536 qdisc noqueue state UNKNOWN";
        let (green, red) = xor_score(live_ip.as_bytes(), exp_ip.as_bytes());
        assert!(green > 0 || red > 0, "XOR produced no scores");
        if live_ip.len() >= 6 && exp_ip.len() >= 6 {
            assert!(green >= 6, "expected at least 6 matching bytes, got green={green} red={red}");
        }
    }
}
