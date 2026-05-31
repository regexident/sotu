use sotu::prelude::*;

struct Start(u8);

struct Stop;

#[derive(Event)]
enum Command {
    Start(Start),
    Stop(Stop),
}

fn main() {}
