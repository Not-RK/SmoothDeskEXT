//! What a key sends to the shell, as xterm does.

/// Keys without a character. `mods`: 1 + Shift + 2·Alt + 4·Ctrl. `app`: the program asked for application cursor keys.
pub fn special(vk: u16, mods: u8, app: bool) -> Option<String> {
    let cursor = |c: char| match mods {
        1 if app => format!("\x1bO{c}"),
        1 => format!("\x1b[{c}"),
        m => format!("\x1b[1;{m}{c}"),
    };
    let tilde = |n: u8| match mods {
        1 => format!("\x1b[{n}~"),
        m => format!("\x1b[{n};{m}~"),
    };
    let function = |c: char| match mods {
        1 => format!("\x1bO{c}"),
        m => format!("\x1b[1;{m}{c}"),
    };
    Some(match vk {
        0x26 => cursor('A'),
        0x28 => cursor('B'),
        0x27 => cursor('C'),
        0x25 => cursor('D'),
        0x24 => cursor('H'),
        0x23 => cursor('F'),
        0x2D => tilde(2),
        0x2E => tilde(3),
        0x21 => tilde(5),
        0x22 => tilde(6),
        0x09 if mods == 2 => "\x1b[Z".into(),
        0x70..=0x73 => function(['P', 'Q', 'R', 'S'][(vk - 0x70) as usize]),
        0x74..=0x7B => tilde([15, 17, 18, 19, 20, 21, 23, 24][(vk - 0x74) as usize]),
        _ => return None,
    })
}

/// A typed character. Windows gives Backspace and Ctrl+Backspace the other way round than shells expect.
pub fn typed(c: char) -> char {
    match c {
        '\u{8}' => '\u{7f}',
        '\u{7f}' => '\u{8}',
        c => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_as_xterm_sends_them() {
        assert_eq!(special(0x26, 1, false).as_deref(), Some("\x1b[A"));
        assert_eq!(special(0x26, 1, true).as_deref(), Some("\x1bOA"));
        assert_eq!(special(0x27, 5, true).as_deref(), Some("\x1b[1;5C"));
        assert_eq!(special(0x2E, 1, false).as_deref(), Some("\x1b[3~"));
        assert_eq!(special(0x7B, 1, false).as_deref(), Some("\x1b[24~"));
        assert_eq!((special(0x41, 1, false), typed('\u{8}')), (None, '\u{7f}'));
    }
}
