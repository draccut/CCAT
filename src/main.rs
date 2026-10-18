use std::env;
use std::fs;

mod language;
mod state;
mod detect_filetype;
mod highlighter;
mod keywords;
mod specials;
mod col;

use crate::state::State;
use crate::detect_filetype::detect_language;
use crate::highlighter::highlight_line;
use crate::col::HighlightConfig;
use crate::language::Language;
use crate::specials::{print_hex_file, log_highlight_line, to_c_array};

const INFO_TEXT: &str = r#"
Syntax: ccat <datei> [Optionen]
@VERSION 2.9.8 Rust

c <filename> <options ...>

Optionen:
    n   = Zeilennummern anzeigen
    r   = Remove all ANSI (save mode)
    a   = print file as C Hexadezimal Array
    x   = print as hex dump

    -s, --stop <nr> letzte auszugebende Zeile
"#;

/**
 * Liest eine Datei und baut daraus einen lesbaren String.
 *
 * Gültige UTF-8-Zeichen (inkl. Steuerzeichen `\n`, `\r`, `\t`
 * und druckbare ASCII) werden direkt übernommen.
 * Ungültige / nicht darstellbare Bytes werden als
 * ` 0xHH` (Hexadezimal) eingefügt.
 *
 * # Arguments
 * * `path`   – Pfad zur Eingabedatei.
 * * `output` – pointer-auf-Ziel-buffer wird vor dem Schreiben geleert
 */
fn read_file_with_hex_fallback(path: &str, output: &mut String) {
    output.clear();
    let bytes = match fs::read(path) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Fehler beim Lesen von '{}': {}", path, e);
            std::process::exit(1);
        }
    };
    output.reserve(bytes.len() * 2);
    let mut i = 0;
    while i < bytes.len() {
        if let Some((ch, len)) = decode_next_utf8_char(&bytes[i..]) {
            output.push(ch);
            i += len;
        } else {
            output.push_str(&format!(" 0x{:02X}", bytes[i]));
            i += 1;
        }
    }
}

/**
 * Versucht, ab dem Anfang von `slice` ein gültiges UTF-8-Zeichen
 * zu dekodieren.
 *
 * Akzeptiert:
 * - Steuerzeichen `\n`, `\r`, `\t`
 * - druckbare ASCII (32–126)
 * - mehrbyte UTF-8 (2–4 Bytes), sofern kein Control-Character
 *
 * # Arguments
 * * `slice` – Rest der Byte-Sequenz.
 *
 * # Returns
 * `Some((char, len))` bei Erfolg, sonst `None`
 *
 * Sequenzen die Shell Injections auslösen könnten werden
 * als Hex Byte ausgegeben. Funktioniert sehr zuverlässig
 * selbst bei Datein die dazu gebut wurden den Terminal Emulator
 * zu cracken.
 */
fn decode_next_utf8_char(slice: &[u8]) -> Option<(char, usize)> {
    if slice.is_empty() {
        return None;
    }
    let byte = slice[0];
    if matches!(byte, b'\n' | b'\r' | b'\t') {
        return Some((byte as char, 1));
    }
    if (32..=126).contains(&byte) {
        return Some((byte as char, 1));
    }
    if byte >= 128 {
        for len in 2..=4 {
            if len > slice.len() {
                break;
            }
            if let Ok(s) = std::str::from_utf8(&slice[..len]) {
                if let Some(ch) = s.chars().next() {
                    if ch.len_utf8() == len {
                        if !ch.is_control() {
                            return Some((ch, len));
                        }
                    }
                }
            }
        }
    }
    None
}

/**
 * Entfernt alle ANSI-Escape-Sequenzen aus einem String.
 *
 * Erkennt Sequenzen der Form `ESC [ ... Letter` und streicht sie.
 * Alle anderen Bytes werden unverändert übernommen.
 *
 * # Arguments
 * * `input`  – Quelltext (kann bereits Highlighting enthalten).
 * * `output` – Ziel-String; wird vor dem Schreiben geleert.
 */
fn remove_ansi_escapes(input: &str, output: &mut String) {
    output.clear();
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1B {
            if i + 1 < bytes.len() && bytes[i + 1] == b'[' {
                i += 2;
                while i < bytes.len() {
                    let b = bytes[i];
                    i += 1;
                    if (b'A'..=b'Z').contains(&b) || (b'a'..=b'z').contains(&b) || (b'@'..=b'~').contains(&b) {
                        break;
                    }
                }
                continue;
            }
        }
        output.push(bytes[i] as char);
        i += 1;
    }
}

/**
 * Parst einen String in eine `u64`-Zahl.
 *
 * Wird für die Option `--stop <nr>` verwendet.
 * Panikt bei ungültiger Eingabe (`parse().unwrap()`).
 *
 * # Arguments
 * * `s` – Zahlen-String (z. B. 10000).
 *
 * # Returns
 * Die geparste Zahl.
 */
fn get_int_by_string(s: String) -> u64
{
    let num: u64 = s.parse().unwrap();
    return num;
}

/**
 * ==================================================================
 * Einstiegspunkt von CCAT
 * ==================================================================
 *
 * Ablauf:
 *
 * 1. Argumente lesen; bei fehlendem Dateinamen Hilfe ausgeben.
 * 2. Optionen (`n`, `r`, `h`, `x`, `a`, `-s`) in den State schreiben.
 * 3. Sprache über detect_language bestimmen.
 * 4. Datei einlesen oder bei Binary-Modus überspringen
 * 5. Je nach Flags einen der Spezialpfade wählen
 *    (
 *      Hex-Dump,
 *      Log-Highlight,
 *      C-Array, Binary, ANSI-Strip,
 *      Markdown, normaler Syntax-Highlight
 *    )
 *
 * 6. Ergebnis auf stdout ausgeben.
 */
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        print!("{}", INFO_TEXT);
        return;
    }
    let mut state = State::new();
    if args.len() >= 3 {
        for ch in args[2].chars() {
            match ch {
                'n' => state.flag_nr = true,
                'r' => state.remove_all_ansi = true,
                'x' => state.hex = true,
                'a' => state.to_c_array = true,
                _ => {}
            }
        }
        if args[2] == "-s" || args[2] == "--stop" {
            state.stop_at_line = get_int_by_string(args[3].clone());
        } else {
            state.stop_at_line = 0xFFFFFFFFFFFFF000;
        }
    }
    let filename = &args[1];
    let lang = detect_language(filename);
    let source_len = 0x1000;
    let mut source: String = String::new();
    read_file_with_hex_fallback(filename, &mut source);
    let mut output = String::with_capacity(source_len * 2);
    let mut jump: bool = false;
    let config = HighlightConfig::default();
    if state.hex {
        print_hex_file(filename, &mut state, &config);
        jump = true;
    }
    if lang == Language::LogFile {
        for line in source.lines() {
            log_highlight_line(line, &mut state, &config);
        }
        jump = true;
    }
    if state.to_c_array {
        to_c_array(filename, &config);
        jump = true;
    }
    if state.remove_all_ansi {
        remove_ansi_escapes(&source, &mut output);
        jump = true;
    }
    if !jump {
        for line in source.lines() {
            let stop_flag: bool = highlight_line(line, lang, &config, &mut output, &mut state);
            if stop_flag {
                break;
            }
        }
    }
    println!("{}", output);
}

