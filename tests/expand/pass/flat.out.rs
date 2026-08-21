use sotu::prelude::*;
struct Lamp;
enum Input {
    Press,
}
impl Lamp {
    fn off(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Transition(State::On.into()),
        }
    }
    fn on(event: &Input) -> Outcome<Self> {
        match event {
            Input::Press => Transition(State::Off.into()),
        }
    }
}
#[allow(missing_docs)]
pub enum State {
    Off,
    On,
}
#[automatically_derived]
impl ::core::convert::From<State> for ::sotu::__private::Target<Lamp> {
    fn from(state: State) -> Self {
        ::sotu::__private::Target::state(state)
    }
}
#[automatically_derived]
impl ::sotu::__private::StateNode<Lamp> for State {
    fn parent(&self) -> ::core::option::Option<::sotu::__private::Never> {
        ::core::option::Option::None
    }
    fn kind(&self) -> ::sotu::__private::StateKind {
        ::sotu::__private::StateKind::Simple
    }
}
#[automatically_derived]
impl ::sotu::__private::Machine for Lamp {
    type State = State;
    type CompositeState = ::sotu::__private::Never;
    type Choice = ::sotu::__private::Never;
    type SubmachineEntry = ::sotu::__private::Never;
    type History = ();
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = ();
    type Error = ::sotu::__private::Never;
    type EntryPoint = ::sotu::__private::Never;
    type ExitPoint = ::sotu::__private::Never;
    fn initial() -> ::sotu::__private::Target<Self> {
        ::core::convert::Into::into(State::Off)
    }
    fn entry_point(entry_point: Self::EntryPoint) -> ::sotu::__private::Target<Self> {
        match entry_point {}
    }
    fn choice_parent(
        choice: &Self::Choice,
    ) -> ::core::option::Option<Self::CompositeState> {
        match *choice {}
    }
}
#[automatically_derived]
impl ::sotu::__private::blocking::Behavior for Lamp {
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Input,
        _context: &mut (),
    ) -> ::core::result::Result<
        ::sotu::__private::Outcome<Self>,
        ::sotu::__private::Never,
    > {
        match state {
            State::Off => ::core::result::Result::Ok(Self::off(event)),
            State::On => ::core::result::Result::Ok(Self::on(event)),
        }
    }
    fn composite_event(
        &mut self,
        composite: ::sotu::__private::Never,
        _event: &Input,
        _context: &mut (),
    ) -> ::core::result::Result<
        ::sotu::__private::Outcome<Self>,
        ::sotu::__private::Never,
    > {
        match composite {}
    }
    fn effect(
        &mut self,
        _effect: (),
        _context: &mut (),
    ) -> ::core::result::Result<(), ::sotu::__private::Never> {
        ::core::result::Result::Ok(())
    }
    fn choice(
        &mut self,
        choice: ::sotu::__private::Never,
        _context: &mut (),
    ) -> ::core::result::Result<
        ::sotu::__private::Target<Self>,
        ::sotu::__private::Never,
    > {
        match choice {}
    }
}
impl Lamp {
    /// Returns the machine without a configuration.
    ///
    /// Call `init` on the result to run the initial transition.
    pub const fn state_machine(
        self,
    ) -> ::sotu::__private::blocking::Uninitialized<Self> {
        ::sotu::__private::blocking::Uninitialized::new(self)
    }
}
fn main() {}
