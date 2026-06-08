use std::fmt::Display;
pub const RESET: &str = "\x1b[0m";

#[derive(Clone, Copy, Default)]
#[repr(u8)]
pub enum Colour {
    #[default]
    None = 0,
    Aqua = 1,
    Blue = 2,
    Orange = 3,
    Yellow = 4,
    Green = 5,
    Purple = 6,
    Red = 7,
}

impl Display for Colour {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Colour::None => RESET,
                Colour::Aqua => "\x1b[36;46m",
                Colour::Blue => "\x1b[34;44m",
                Colour::Orange => "\x1b[48;5;215m\x1b[38;5;215m",
                Colour::Yellow => "\x1b[93;103m",
                Colour::Green => "\x1b[32;42m",
                Colour::Purple => "\x1b[35;45m",
                Colour::Red => "\x1b[31;41m",
            }
        )
    }
}
