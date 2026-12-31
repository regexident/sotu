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
impl Washer {
    fn idle(event: &Input) -> Outcome<Self> {
        match event {
            Input::Start => {
                Transition(Target::from(CompositeState::Cycle).with(Effect::Started))
            }
            Input::Rinsed => Transition(Target::history(CompositeState::Cycle)),
            _ => Unhandled,
        }
    }
    fn cycle(event: &Input) -> Outcome<Self> {
        match event {
            Input::Open => Transition(Target::exit(Exit::Opened)),
            _ => Unhandled,
        }
    }
    fn wash(event: &Input) -> Outcome<Self> {
        match event {
            Input::Start => Handled,
            _ => Unhandled,
        }
    }
    fn rinse(event: &Input, passes: &mut u8) -> Outcome<Self> {
        match event {
            Input::Rinsed if *passes > 0 => Transition(Choice::AfterRinse.into()),
            _ => Unhandled,
        }
    }
    fn after_rinse(&self) -> Target<Self> {
        Target::from(State::Spin)
    }
    fn spin(event: &Input) -> Outcome<Self> {
        match event {
            Input::Rinsed => Transition(Target::from(State::Done)),
            _ => Unhandled,
        }
    }
    fn done() {}
    fn lock_door(&mut self) {}
    fn count_pass(passes: &mut u8) {
        *passes += 1;
    }
    fn finish() -> Outcome<Self> {
        Transition(Target::from(State::Idle))
    }
    fn apply(effect: Effect) {
        match effect {
            Effect::Started => {}
        }
    }
}
#[allow(missing_docs)]
pub enum State {
    Idle,
    Rinse { passes: u8 },
    Spin,
    Done,
}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::clone::Clone for State {
    #[inline]
    fn clone(&self) -> State {
        match self {
            State::Idle => State::Idle,
            State::Rinse { passes: __self_0 } => {
                State::Rinse {
                    passes: ::core::clone::Clone::clone(__self_0),
                }
            }
            State::Spin => State::Spin,
            State::Done => State::Done,
        }
    }
}
#[allow(missing_docs)]
pub enum CompositeState {
    Cycle,
    Wash,
}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::marker::Copy for CompositeState {}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::clone::Clone for CompositeState {
    #[inline]
    fn clone(&self) -> CompositeState {
        *self
    }
}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::cmp::Eq for CompositeState {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {}
}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::marker::StructuralPartialEq for CompositeState {}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::cmp::PartialEq for CompositeState {
    #[inline]
    fn eq(&self, other: &CompositeState) -> bool {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        let __arg1_discr = ::core::intrinsics::discriminant_value(other);
        __self_discr == __arg1_discr
    }
}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::hash::Hash for CompositeState {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {
        let __self_discr = ::core::intrinsics::discriminant_value(self);
        ::core::hash::Hash::hash(&__self_discr, state)
    }
}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::fmt::Debug for CompositeState {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(
            f,
            match self {
                CompositeState::Cycle => "Cycle",
                CompositeState::Wash => "Wash",
            },
        )
    }
}
#[allow(missing_docs)]
pub enum Choice {
    AfterRinse,
}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::marker::Copy for Choice {}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::clone::Clone for Choice {
    #[inline]
    fn clone(&self) -> Choice {
        *self
    }
}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::cmp::Eq for Choice {
    #[inline]
    #[doc(hidden)]
    #[coverage(off)]
    fn assert_receiver_is_total_eq(&self) -> () {}
}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::marker::StructuralPartialEq for Choice {}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::cmp::PartialEq for Choice {
    #[inline]
    fn eq(&self, other: &Choice) -> bool {
        true
    }
}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::hash::Hash for Choice {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) -> () {}
}
#[automatically_derived]
#[allow(missing_docs)]
impl ::core::fmt::Debug for Choice {
    #[inline]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f, "AfterRinse")
    }
}
#[doc(hidden)]
pub struct History {
    slot_0: ::core::option::Option<State>,
    slot_1: ::core::option::Option<State>,
}
#[automatically_derived]
impl ::core::default::Default for History {
    fn default() -> Self {
        Self {
            slot_0: ::core::option::Option::None,
            slot_1: ::core::option::Option::None,
        }
    }
}
#[automatically_derived]
impl ::core::convert::From<State> for ::sotu::__private::Target<Washer> {
    fn from(state: State) -> Self {
        ::sotu::__private::Target::state(state)
    }
}
#[automatically_derived]
impl ::core::convert::From<CompositeState> for ::sotu::__private::Target<Washer> {
    fn from(composite: CompositeState) -> Self {
        ::sotu::__private::Target::composite(composite)
    }
}
#[automatically_derived]
impl ::core::convert::From<Choice> for ::sotu::__private::Target<Washer> {
    fn from(choice: Choice) -> Self {
        ::sotu::__private::Target::choice(choice)
    }
}
#[automatically_derived]
impl ::sotu::__private::StateNode<Washer> for State {
    fn parent(&self) -> ::core::option::Option<CompositeState> {
        match self {
            State::Rinse { .. } => ::core::option::Option::Some(CompositeState::Wash),
            State::Spin => ::core::option::Option::Some(CompositeState::Cycle),
            State::Done => ::core::option::Option::Some(CompositeState::Cycle),
            _ => ::core::option::Option::None,
        }
    }
    fn kind(&self) -> ::sotu::__private::StateKind {
        match self {
            State::Done => ::sotu::__private::StateKind::Final,
            _ => ::sotu::__private::StateKind::Simple,
        }
    }
}
#[automatically_derived]
impl ::sotu::__private::CompositeNode<Washer> for CompositeState {
    fn parent(self) -> ::core::option::Option<Self> {
        match self {
            Self::Wash => ::core::option::Option::Some(Self::Cycle),
            _ => ::core::option::Option::None,
        }
    }
    fn initial(self) -> ::sotu::__private::Target<Washer> {
        match self {
            Self::Cycle => ::core::convert::Into::into(CompositeState::Wash),
            Self::Wash => ::core::convert::Into::into(State::Rinse { passes: 0 }),
        }
    }
    fn history(self) -> ::core::option::Option<::sotu::__private::HistoryKind> {
        match self {
            Self::Cycle => {
                ::core::option::Option::Some(::sotu::__private::HistoryKind::Deep)
            }
            Self::Wash => {
                ::core::option::Option::Some(::sotu::__private::HistoryKind::Shallow)
            }
        }
    }
    fn history_default(
        self,
    ) -> ::core::option::Option<::sotu::__private::Target<Washer>> {
        match self {
            Self::Cycle => {
                ::core::option::Option::Some(::core::convert::Into::into(State::Spin))
            }
            _ => ::core::option::Option::None,
        }
    }
}
#[automatically_derived]
impl ::sotu::__private::HistoryStore<Washer> for History {
    fn record(&mut self, composite: CompositeState, state: &State) {
        match composite {
            CompositeState::Cycle => {
                self.slot_0 = ::core::option::Option::Some(
                    ::core::clone::Clone::clone(state),
                );
            }
            CompositeState::Wash => {
                self.slot_1 = ::core::option::Option::Some(
                    ::core::clone::Clone::clone(state),
                );
            }
        }
    }
    fn get(&self, composite: CompositeState) -> ::core::option::Option<&State> {
        match composite {
            CompositeState::Cycle => ::core::option::Option::as_ref(&self.slot_0),
            CompositeState::Wash => ::core::option::Option::as_ref(&self.slot_1),
        }
    }
    fn copy(&self, composite: CompositeState) -> ::core::option::Option<State> {
        match composite {
            CompositeState::Cycle => ::core::clone::Clone::clone(&self.slot_0),
            CompositeState::Wash => ::core::clone::Clone::clone(&self.slot_1),
        }
    }
}
#[automatically_derived]
impl ::sotu::__private::Machine for Washer {
    type State = State;
    type CompositeState = CompositeState;
    type Choice = Choice;
    type SubmachineEntry = ::sotu::__private::Never;
    type History = History;
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Effect;
    type Error = ::sotu::__private::Never;
    type EntryPoint = ::sotu::__private::Never;
    type ExitPoint = Exit;
    fn initial() -> ::sotu::__private::Target<Self> {
        ::core::convert::Into::into(State::Idle)
    }
    fn entry_point(entry_point: Self::EntryPoint) -> ::sotu::__private::Target<Self> {
        match entry_point {}
    }
    fn choice_parent(
        choice: &Self::Choice,
    ) -> ::core::option::Option<Self::CompositeState> {
        match *choice {
            Choice::AfterRinse => ::core::option::Option::Some(CompositeState::Cycle),
        }
    }
}
#[automatically_derived]
impl ::sotu::__private::blocking::Behavior for Washer {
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
            State::Idle => ::core::result::Result::Ok(Self::idle(event)),
            State::Rinse { passes, .. } => {
                ::core::result::Result::Ok(Self::rinse(event, passes))
            }
            State::Spin => ::core::result::Result::Ok(Self::spin(event)),
            State::Done => {
                let _ = Self::done;
                if true {
                    if !false {
                        {
                            ::core::panicking::panic_fmt(
                                format_args!(
                                    "The engine does not offer an event to a final state.",
                                ),
                            );
                        }
                    }
                }
                ::core::result::Result::Ok(::sotu::__private::Outcome::Unhandled)
            }
        }
    }
    fn state_entry(
        &mut self,
        state: &mut State,
        _context: &mut (),
    ) -> ::core::result::Result<(), ::sotu::__private::Never> {
        match state {
            State::Rinse { passes, .. } => {
                ::core::result::Result::Ok(Self::count_pass(passes))
            }
            _ => ::core::result::Result::Ok(()),
        }
    }
    fn composite_entry(
        &mut self,
        composite: CompositeState,
        _context: &mut (),
    ) -> ::core::result::Result<(), ::sotu::__private::Never> {
        match composite {
            CompositeState::Cycle => ::core::result::Result::Ok(Self::lock_door(self)),
            _ => ::core::result::Result::Ok(()),
        }
    }
    fn composite_completion(
        &mut self,
        composite: CompositeState,
        _context: &mut (),
    ) -> ::core::result::Result<
        ::sotu::__private::Outcome<Self>,
        ::sotu::__private::Never,
    > {
        match composite {
            CompositeState::Cycle => ::core::result::Result::Ok(Self::finish()),
            _ => ::core::result::Result::Ok(::sotu::__private::Outcome::Unhandled),
        }
    }
    fn composite_event(
        &mut self,
        composite: CompositeState,
        event: &Input,
        _context: &mut (),
    ) -> ::core::result::Result<
        ::sotu::__private::Outcome<Self>,
        ::sotu::__private::Never,
    > {
        match composite {
            CompositeState::Cycle => ::core::result::Result::Ok(Self::cycle(event)),
            CompositeState::Wash => ::core::result::Result::Ok(Self::wash(event)),
        }
    }
    fn effect(
        &mut self,
        effect: Effect,
        _context: &mut (),
    ) -> ::core::result::Result<(), ::sotu::__private::Never> {
        ::core::result::Result::Ok(Self::apply(effect))
    }
    fn choice(
        &mut self,
        choice: Choice,
        _context: &mut (),
    ) -> ::core::result::Result<
        ::sotu::__private::Target<Self>,
        ::sotu::__private::Never,
    > {
        match choice {
            Choice::AfterRinse => ::core::result::Result::Ok(Self::after_rinse(self)),
        }
    }
}
impl Washer {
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
