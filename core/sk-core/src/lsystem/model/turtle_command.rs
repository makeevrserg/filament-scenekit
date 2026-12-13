#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum TurtleCommand {
    Forward { draw: bool, scale: f64 },
    Offset { draw: bool },
    MoveTo { draw: bool },
    Return,
    Turn { axis: TurnAxis, sign: f64 },
    TurnAround,
    RollAround,
    Push,
    Pop,
    Step { divide: bool },
    Width { divide: bool },
    Angle,
    Cut,
    Tropism,
    Level,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TurnAxis {
    Heading,
    Left,
    Up,
}
