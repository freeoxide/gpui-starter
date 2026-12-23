use std::io::Write;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const TAGLINE: &str = "Desktop apps in Rust with GPUI";
pub const WEBSITE: &str = "gpui-starter.freeoxide.com";

pub const BANNER_ROWS: [&str; 6] = [
    "  ███████  ████████  ███   ███  ███",
    " ███   ██  ███   ██  ███   ███  ███",
    " ███       ████████  ███   ███  ███",
    " ███ ████  ███       ███   ███  ███",
    "███  ███   ███       ███   ███  ███",
    " ███████   ███        ███████   ███",
];

pub const BANNER_RGB: [(u8, u8, u8); 6] = [
    (240, 248, 255),
    (212, 240, 255),
    (179, 222, 255),
    (145, 187, 255),
    (123, 155, 255),
    (111, 127, 255),
];

pub const PILL_BG: (u8, u8, u8) = (174, 218, 255);
pub const PILL_FG: (u8, u8, u8) = (12, 16, 26);
pub const RAIL_RGB: (u8, u8, u8) = (90, 98, 118);
pub const DIAMOND_RGB: (u8, u8, u8) = (106, 224, 148);
pub const ACTIVE_RGB: (u8, u8, u8) = (158, 210, 255);
pub const MUTED_RGB: (u8, u8, u8) = (140, 148, 166);
pub const LINK_RGB: (u8, u8, u8) = (123, 155, 255);
pub const ERROR_RGB: (u8, u8, u8) = (248, 113, 113);
pub const WARN_RGB: (u8, u8, u8) = (250, 204, 21);

pub fn color_enabled(is_tty: bool) -> bool {
    is_tty && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
}

fn fg(color: bool, rgb: (u8, u8, u8), text: &str) -> String {
    if color {
        format!("\x1b[38;2;{};{};{}m{text}\x1b[0m", rgb.0, rgb.1, rgb.2)
    } else {
        text.to_string()
    }
}

fn bold(color: bool, text: &str) -> String {
    if color {
        format!("\x1b[1m{text}\x1b[0m")
    } else {
        text.to_string()
    }
}

fn pill(color: bool, label: &str) -> String {
    if color {
        format!(
            "\x1b[48;2;{};{};{}m\x1b[38;2;{};{};{}m\x1b[1m {label} \x1b[0m",
            PILL_BG.0, PILL_BG.1, PILL_BG.2, PILL_FG.0, PILL_FG.1, PILL_FG.2
        )
    } else {
        format!("[{label}]")
    }
}

pub fn write_banner(out: &mut impl Write, color: bool) {
    let _ = writeln!(out);
    for (row, rgb) in BANNER_ROWS.iter().zip(BANNER_RGB) {
        let _ = writeln!(out, "  {}", fg(color, rgb, row));
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "  {} {} {}   {}",
        fg(color, ACTIVE_RGB, &format!("v{VERSION}")),
        fg(color, MUTED_RGB, "·"),
        fg(color, MUTED_RGB, TAGLINE),
        fg(color, LINK_RGB, WEBSITE),
    );
    let _ = writeln!(out);
}

pub fn write_rail_header(out: &mut impl Write, color: bool, label: &str) {
    let _ = writeln!(out, "{}  {}", fg(color, RAIL_RGB, "┌"), pill(color, label));
    let _ = writeln!(out, "{}", fg(color, RAIL_RGB, "│"));
}

pub fn write_rail_step(out: &mut impl Write, color: bool, label: &str, value: Option<&str>) {
    let _ = writeln!(
        out,
        "{}  {}",
        fg(color, DIAMOND_RGB, "◇"),
        bold(color, label)
    );
    if let Some(value) = value {
        let _ = writeln!(
            out,
            "{}  {}",
            fg(color, RAIL_RGB, "│"),
            fg(color, MUTED_RGB, value)
        );
    }
    let _ = writeln!(out, "{}", fg(color, RAIL_RGB, "│"));
}

pub fn write_rail_warn(out: &mut impl Write, color: bool, message: &str) {
    let _ = writeln!(
        out,
        "{}  {}",
        fg(color, WARN_RGB, "▲"),
        fg(color, WARN_RGB, message)
    );
    let _ = writeln!(out, "{}", fg(color, RAIL_RGB, "│"));
}

pub fn write_rail_end(out: &mut impl Write, color: bool, message: &str) {
    let _ = writeln!(out, "{}  {message}", fg(color, RAIL_RGB, "└"));
}
