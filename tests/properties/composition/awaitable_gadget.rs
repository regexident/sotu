//! The child machine `Gadget` of the `composition` fixture, generated for the
//! awaitable engine.
//!
//! The machine has the states, the transitions and the data of the machine in
//! "gadget.rs". Every function except the functions of the final states is an
//! `async fn`. Each call writes its entry to the trace, then suspends as often
//! as the step asks, and then fails if the step selects the call.

use sotu::prelude::*;

use super::description::gadget as description;
use super::{
    Effect, G_BAIL, G_CLASH, G_FINISH, G_HOLD, G_NOTE, G_PICK, G_QUIT, G_REACH, G_STEP, G_STOP,
    GadgetEntry, GadgetExit, GadgetInput,
};
use crate::harness::{Fault, GUARD_A, GUARD_B, GUARD_C, GUARD_D, Log, Slot};
use crate::model::{Call, Configuration, Name};
use crate::subject::configuration_of;

/// The child machine. It holds no data of its own.
#[derive(Default, Debug)]
pub(crate) struct Gadget;

#[state_machine(
    initial = Target::from(CompositeState::Region).with(Effect::GadgetStart),
    event = input: GadgetInput,
    context = log: Log,
    effect = Effect,
    error = Fault,
    recovery = recover,
    entry_point = GadgetEntry,
    exit_point = GadgetExit,
    visibility = pub(crate),
)]
impl Gadget {
    #[composite_state(
        initial = Target::from(State::Leaf {
            slot: Slot::new("Leaf", 3),
        })
        .with(Effect::RegionInitial),
        entry = enter_region,
        exit = leave_region,
        completion = complete_region,
        history = shallow,
    )]
    async fn region(input: &GadgetInput, log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.composite_paused(Call::event("Region")).await?;

        Ok(match input.0.kind {
            G_CLASH => Transition(Target::from(CompositeState::Region).with(Effect::Taken)),
            G_STOP => Transition(Target::from(State::Rest).with(Effect::Left)),
            G_BAIL => Transition(Target::exit(GadgetExit::Failed).with(Effect::Bailed)),
            _ => Unhandled,
        })
    }

    #[state(parent = region, entry = enter_leaf, exit = leave_leaf)]
    async fn leaf(
        input: &GadgetInput,
        log: &mut Log,
        slot: &mut Slot,
    ) -> Result<Outcome<Self>, Fault> {
        log.simple_paused(Call::event("Leaf").with_data(slot.value))
            .await?;

        Ok(match input.0.kind {
            G_NOTE => Handled,
            G_STEP => Transition(Target::from(State::Side).with(Effect::Taken)),
            G_FINISH => Transition(Target::from(State::Finished).with(Effect::Taken)),
            G_QUIT => Transition(Target::exit(GadgetExit::Done).with(Effect::Quit)),
            G_PICK => Transition(Target::from(Choice::Pick).with(Effect::Taken)),
            _ => Unhandled,
        })
    }

    #[state(parent = region, entry = enter_side, exit = leave_side)]
    async fn side(input: &GadgetInput, log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.simple_paused(Call::event("Side")).await?;

        Ok(match input.0.kind {
            G_NOTE if input.0.bits & GUARD_A != 0 => Handled,
            G_STEP => Transition(
                Target::from(State::Leaf {
                    slot: Slot::new("Leaf", input.0.bits),
                })
                .with(Effect::Taken),
            ),
            G_FINISH => Transition(Target::from(State::Sealed).with(Effect::Taken)),
            G_STOP => Transition(Target::terminate().with(Effect::Taken)),
            G_QUIT => Transition(Target::exit(GadgetExit::Failed).with(Effect::Bailed)),
            G_PICK => Transition(Target::from(Choice::Pick).with(Effect::Taken)),
            _ => Unhandled,
        })
    }

    #[final_state(parent = region)]
    fn sealed() {}

    #[state(entry = enter_rest, exit = leave_rest, completion = complete_rest)]
    async fn rest(input: &GadgetInput, log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.simple_paused(Call::event("Rest")).await?;

        Ok(match input.0.kind {
            G_STEP => Transition(Target::from(CompositeState::Region).with(Effect::Taken)),
            G_FINISH => Transition(Target::from(State::Finished)),
            G_QUIT => Transition(Target::exit(GadgetExit::Done).with(Effect::Quit)),
            G_HOLD => Defer,
            G_REACH => Transition(Target::history(CompositeState::Region).with(Effect::Taken)),
            _ => Unhandled,
        })
    }

    #[final_state]
    fn finished() {}

    #[choice(parent = region)]
    async fn pick(log: &mut Log) -> Result<Target<Self>, Fault> {
        log.simple_paused(Call::choice("Pick")).await?;

        let bits = log.event.bits;

        Ok(if bits & (GUARD_C | GUARD_D) == GUARD_C | GUARD_D {
            Target::exit(GadgetExit::Failed).with(Effect::Picked)
        } else if bits & GUARD_C != 0 {
            Target::exit(GadgetExit::Picked).with(Effect::Picked)
        } else {
            Target::from(State::Side).with(Effect::Taken)
        })
    }

    async fn enter_region(log: &mut Log) -> Result<(), Fault> {
        log.composite_paused(Call::entry("Region")).await
    }

    async fn leave_region(log: &mut Log) -> Result<(), Fault> {
        log.composite_paused(Call::exit("Region")).await
    }

    async fn complete_region(log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.composite_paused(Call::completion("Region")).await?;

        match log.event.bits & GUARD_D != 0 {
            true => Ok(Transition(
                Target::from(State::Rest).with(Effect::Completed),
            )),
            false => Ok(Unhandled),
        }
    }

    async fn enter_leaf(log: &mut Log, slot: &mut Slot) -> Result<(), Fault> {
        slot.enter();

        log.simple_paused(Call::entry("Leaf").with_data(slot.value))
            .await
    }

    async fn leave_leaf(log: &mut Log, slot: &Slot) -> Result<(), Fault> {
        log.simple_paused(Call::exit("Leaf").with_data(slot.value))
            .await
    }

    async fn enter_side(log: &mut Log) -> Result<(), Fault> {
        log.simple_paused(Call::entry("Side")).await
    }

    async fn leave_side(log: &mut Log) -> Result<(), Fault> {
        log.simple_paused(Call::exit("Side")).await
    }

    async fn enter_rest(log: &mut Log) -> Result<(), Fault> {
        log.simple_paused(Call::entry("Rest")).await
    }

    async fn leave_rest(log: &mut Log) -> Result<(), Fault> {
        log.simple_paused(Call::exit("Rest")).await
    }

    async fn complete_rest(log: &mut Log) -> Result<Outcome<Self>, Fault> {
        log.simple_paused(Call::completion("Rest")).await?;

        match log.event.bits & GUARD_B != 0 {
            true => Ok(Transition(
                Target::from(State::Finished).with(Effect::Completed),
            )),
            false => Ok(Unhandled),
        }
    }

    #[effect]
    async fn apply(effect: Effect, log: &mut Log) -> Result<(), Fault> {
        log.simple_paused(Call::effect(effect.name())).await
    }

    async fn recover(_error: &Fault, log: &mut Log) -> Target<Self> {
        log.note_paused(Call::recovery()).await;

        Target::from(State::Rest).with(Effect::Recovered)
    }

    #[entry_point]
    fn enter(entry: GadgetEntry) -> Target<Self> {
        match entry {
            GadgetEntry::Initial => Target::from(CompositeState::Region).with(Effect::GadgetStart),
            GadgetEntry::Inside => Target::from(State::Leaf {
                slot: Slot::new("Leaf", 7),
            })
            .with(Effect::Entered),
            GadgetEntry::Region => Target::from(CompositeState::Region).with(Effect::Entered),
            GadgetEntry::Recall => Target::history(CompositeState::Region).with(Effect::Entered),
            GadgetEntry::Parked => Target::from(State::Rest).with(Effect::Entered),
            GadgetEntry::Done => Target::from(State::Finished).with(Effect::Entered),
        }
    }
}

/// Returns the configuration of the child in `state`.
pub(crate) fn configuration(state: &State) -> Configuration {
    let (leaf, data): (Name, Option<u32>) = match state {
        State::Leaf { slot } => ("Leaf", Some(slot.value)),
        State::Side => ("Side", None),
        State::Sealed => ("Sealed", None),
        State::Rest => ("Rest", None),
        State::Finished => ("Finished", None),
    };

    configuration_of(&description(), leaf, data)
}

/// Returns the state of the child that has the configuration `configuration`.
///
/// # Panics
///
/// Panics if the configuration names no state of the child, or gives data to a
/// state that has none.
pub(crate) fn resumed(configuration: &Configuration) -> State {
    let Some(leaf) = configuration.active.last() else {
        panic!("the configuration has no state");
    };

    match (leaf.name, leaf.data) {
        ("Leaf", Some(value)) => State::Leaf {
            slot: Slot::entered("Leaf", value),
        },
        ("Side", None) => State::Side,
        ("Sealed", None) => State::Sealed,
        ("Rest", None) => State::Rest,
        ("Finished", None) => State::Finished,
        (name, data) => panic!("the child has no state `{name}` with the data {data:?}"),
    }
}

#[cfg(test)]
mod tests {
    use sotu::awaitable::Uninitialized;

    use super::*;
    use crate::harness::{Input, discard_drops, poll_to_end};

    fn event(kind: u32, bits: u32) -> GadgetInput {
        GadgetInput(Input { kind, bits })
    }

    #[test]
    fn child_started_alone_suspends_in_each_call_as_often_as_the_step_asks() {
        discard_drops();

        let mut log = Log::default();

        log.set_pauses(2);

        let (result, pending) = poll_to_end(Uninitialized::new(Gadget).try_init(&mut log));
        let machine =
            result.unwrap_or_else(|failure| panic!("the start failed: {:?}", failure.error));

        assert_eq!(
            log.finish(),
            [
                Call::effect("GadgetStart"),
                Call::entry("Region"),
                Call::effect("RegionInitial"),
                Call::entry("Leaf").with_data(3),
            ]
        );
        assert_eq!(pending, 8);
        assert_eq!(
            machine.state().map(configuration),
            Some(configuration_of(&description(), "Leaf", Some(3)))
        );
    }

    #[test]
    fn child_started_alone_leaves_the_leaf_for_the_side_and_drops_the_data_of_the_leaf() {
        discard_drops();

        let mut log = Log::default();
        let (result, _) = poll_to_end(Uninitialized::new(Gadget).try_init(&mut log));
        let mut machine =
            result.unwrap_or_else(|failure| panic!("the start failed: {:?}", failure.error));

        log.finish();

        let (response, _) = poll_to_end(machine.handle(event(G_STEP, 0), &mut log));

        assert!(matches!(response, Ok(sotu::Response::Transitioned)));
        assert_eq!(
            log.finish(),
            [
                Call::event("Leaf").with_data(3),
                Call::exit("Leaf").with_data(3),
                Call::dropped("Leaf", 3),
                Call::effect("Taken"),
                Call::entry("Side"),
            ]
        );
        assert_eq!(
            machine.state().map(configuration),
            Some(configuration_of(&description(), "Side", None))
        );
    }

    #[test]
    fn configuration_and_resumed_state_are_the_inverse_of_each_other_for_every_state() {
        let leaf = description();
        let states = [
            configuration_of(&leaf, "Leaf", Some(11)),
            configuration_of(&leaf, "Side", None),
            configuration_of(&leaf, "Sealed", None),
            configuration_of(&leaf, "Rest", None),
            configuration_of(&leaf, "Finished", None),
        ];

        for expected in states {
            assert_eq!(configuration(&resumed(&expected)), expected);
        }
    }
}
