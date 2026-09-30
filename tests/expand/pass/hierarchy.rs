use sotu::prelude::*;

struct Washer;

enum Input {
    Start,
    Rinsed,
    Open,
}

enum Effect {
    Started,
}

enum Exit {
    Opened,
}

#[state_machine(
    initial = State::Idle,
    event = Input,
    effect = Effect,
    exit_point = Exit,
)]
impl Washer {
    #[state]
    fn idle(event: &Input) -> Outcome<Self> {
        match event {
            Input::Start => Transition(Target::from(CompositeState::Cycle).with(Effect::Started)),
            Input::Rinsed => Transition(Target::history(CompositeState::Cycle)),
            _ => Unhandled,
        }
    }

    #[composite_state(
        initial = CompositeState::Wash,
        entry = lock_door,
        completion = finish,
        history = deep(State::Spin),
    )]
    fn cycle(event: &Input) -> Outcome<Self> {
        match event {
            Input::Open => Transition(Target::exit(Exit::Opened)),
            _ => Unhandled,
        }
    }

    #[composite_state(parent = cycle, initial = State::Rinse { passes: 0 }, history = shallow)]
    fn wash(event: &Input) -> Outcome<Self> {
        match event {
            Input::Start => Handled,
            _ => Unhandled,
        }
    }

    #[state(parent = wash, entry = count_pass)]
    fn rinse(event: &Input, passes: &mut u8) -> Outcome<Self> {
        match event {
            Input::Rinsed if *passes > 0 => Transition(Choice::AfterRinse.into()),
            _ => Unhandled,
        }
    }

    #[choice(parent = cycle)]
    fn after_rinse(&self) -> Target<Self> {
        Target::from(State::Spin)
    }

    #[state(parent = cycle)]
    fn spin(event: &Input) -> Outcome<Self> {
        match event {
            Input::Rinsed => Transition(Target::from(State::Done)),
            _ => Unhandled,
        }
    }

    #[final_state(parent = cycle)]
    fn done() {}

    fn lock_door(&mut self) {}

    fn count_pass(passes: &mut u8) {
        *passes += 1;
    }

    fn finish() -> Outcome<Self> {
        Transition(Target::from(State::Idle))
    }

    #[effect]
    fn apply(effect: Effect) {
        match effect {
            Effect::Started => {}
        }
    }
}

fn main() {}
