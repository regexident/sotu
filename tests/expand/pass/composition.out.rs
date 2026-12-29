use sotu::prelude::*;
use sotu::{EventMap, Submachine};
mod motor {
    use sotu::prelude::*;
    pub struct Motor;
    pub enum Signal {
        Spin,
        Halt,
    }
    pub enum Entry {
        Warm,
    }
    pub enum Exit {
        Done,
    }
    impl Motor {
        fn enter_at(entry_point: Entry) -> Target<Self> {
            match entry_point {
                Entry::Warm => State::Turning.into(),
            }
        }
        fn still(event: &Signal) -> Outcome<Self> {
            match event {
                Signal::Spin => Transition(State::Turning.into()),
                Signal::Halt => Unhandled,
            }
        }
        fn turning(event: &Signal, context: &mut u32) -> Outcome<Self> {
            match event {
                Signal::Spin => {
                    *context += 1;
                    Handled
                }
                Signal::Halt => Transition(Target::exit(Exit::Done)),
            }
        }
    }
    #[allow(missing_docs)]
    pub enum State {
        Still,
        Turning,
    }
    #[automatically_derived]
    impl ::core::convert::From<State> for ::sotu::__private::Target<Motor> {
        fn from(state: State) -> Self {
            ::sotu::__private::Target::state(state)
        }
    }
    #[automatically_derived]
    impl ::sotu::__private::StateNode<Motor> for State {
        fn parent(&self) -> ::core::option::Option<::sotu::__private::Never> {
            ::core::option::Option::None
        }
        fn kind(&self) -> ::sotu::__private::StateKind {
            ::sotu::__private::StateKind::Simple
        }
    }
    #[automatically_derived]
    impl ::sotu::__private::Machine for Motor {
        type State = State;
        type CompositeState = ::sotu::__private::Never;
        type Choice = ::sotu::__private::Never;
        type SubmachineEntry = ::sotu::__private::Never;
        type History = ();
        type Event = Signal;
        type Context<'ctx, 'data: 'ctx> = u32;
        type Effect = ();
        type Error = ::sotu::__private::Never;
        type EntryPoint = Entry;
        type ExitPoint = Exit;
        fn initial() -> ::sotu::__private::Target<Self> {
            ::core::convert::Into::into(State::Still)
        }
        fn entry_point(
            entry_point: Self::EntryPoint,
        ) -> ::sotu::__private::Target<Self> {
            Self::enter_at(entry_point)
        }
        fn choice_parent(
            choice: &Self::Choice,
        ) -> ::core::option::Option<Self::CompositeState> {
            match *choice {}
        }
    }
    #[automatically_derived]
    impl ::sotu::__private::blocking::Behavior for Motor {
        fn state_event(
            &mut self,
            state: &mut State,
            event: &Signal,
            context: &mut u32,
        ) -> ::core::result::Result<
            ::sotu::__private::Outcome<Self>,
            ::sotu::__private::Never,
        > {
            match state {
                State::Still => ::core::result::Result::Ok(Self::still(event)),
                State::Turning => {
                    ::core::result::Result::Ok(Self::turning(event, context))
                }
            }
        }
        fn composite_event(
            &mut self,
            composite: ::sotu::__private::Never,
            _event: &Signal,
            _context: &mut u32,
        ) -> ::core::result::Result<
            ::sotu::__private::Outcome<Self>,
            ::sotu::__private::Never,
        > {
            match composite {}
        }
        fn effect(
            &mut self,
            _effect: (),
            _context: &mut u32,
        ) -> ::core::result::Result<(), ::sotu::__private::Never> {
            ::core::result::Result::Ok(())
        }
        fn choice(
            &mut self,
            choice: ::sotu::__private::Never,
            _context: &mut u32,
        ) -> ::core::result::Result<
            ::sotu::__private::Target<Self>,
            ::sotu::__private::Never,
        > {
            match choice {}
        }
    }
    impl Motor {
        /// Returns the machine without a configuration.
        ///
        /// Call `init` on the result to run the initial transition.
        pub const fn state_machine(
            self,
        ) -> ::sotu::__private::blocking::Uninitialized<Self> {
            ::sotu::__private::blocking::Uninitialized::new(self)
        }
    }
}
struct Washer {
    motor: Submachine<motor::Motor>,
}
enum Input {
    Start,
    Agitate,
    Stop,
}
struct Parts<'data> {
    turns: &'data mut u32,
    cycles: u32,
}
struct MotorMap;
impl EventMap<Input, motor::Signal> for MotorMap {
    fn project(event: Input) -> Result<motor::Signal, Input> {
        match event {
            Input::Agitate => Ok(motor::Signal::Spin),
            Input::Stop => Ok(motor::Signal::Halt),
            Input::Start => Err(event),
        }
    }
    fn embed(event: motor::Signal) -> Input {
        match event {
            motor::Signal::Spin => Input::Agitate,
            motor::Signal::Halt => Input::Stop,
        }
    }
}
impl Washer {
    fn idle(event: &Input) -> Outcome<Self> {
        match event {
            Input::Start => Transition(State::washing_via(motor::Entry::Warm)),
            _ => Unhandled,
        }
    }
    fn washing() -> Outcome<Self> {
        Unhandled
    }
    fn lock(context: &mut Parts<'_>) {
        context.cycles += 1;
    }
    fn unlock() {}
    fn motor_context<'a, 'ctx, 'data: 'ctx>(
        context: &'a mut Parts<'data>,
    ) -> &'a mut u32 {
        context.turns
    }
    fn after_motor(exit_point: motor::Exit) -> Target<Self> {
        match exit_point {
            motor::Exit::Done => State::Idle.into(),
        }
    }
}
#[allow(missing_docs)]
pub enum State {
    Idle,
    Washing,
}
#[doc(hidden)]
pub enum SubmachineEntry {
    Washing(
        ::core::option::Option<<motor::Motor as ::sotu::__private::Machine>::EntryPoint>,
    ),
}
impl State {
    ///Returns the target that enters the submachine state `Washing` through the default entry of its child.
    pub fn washing() -> ::sotu::__private::Target<Washer> {
        ::sotu::__private::Target::submachine(
            SubmachineEntry::Washing(::core::option::Option::None),
        )
    }
    ///Returns the target that enters the submachine state `Washing` through the entry point `entry_point` of its child.
    #[allow(dead_code, reason = "the child may have no entry point")]
    pub fn washing_via(
        entry_point: <motor::Motor as ::sotu::__private::Machine>::EntryPoint,
    ) -> ::sotu::__private::Target<Washer> {
        ::sotu::__private::Target::submachine(
            SubmachineEntry::Washing(::core::option::Option::Some(entry_point)),
        )
    }
}
#[automatically_derived]
impl ::core::convert::From<State> for ::sotu::__private::Target<Washer> {
    fn from(state: State) -> Self {
        ::sotu::__private::Target::state(state)
    }
}
#[automatically_derived]
impl ::sotu::__private::StateNode<Washer> for State {
    fn parent(&self) -> ::core::option::Option<::sotu::__private::Never> {
        ::core::option::Option::None
    }
    fn kind(&self) -> ::sotu::__private::StateKind {
        match self {
            State::Washing => ::sotu::__private::StateKind::Submachine,
            _ => ::sotu::__private::StateKind::Simple,
        }
    }
}
#[doc(hidden)]
struct WashingBinding;
#[automatically_derived]
impl ::sotu::__private::submachine::blocking::Binding<Washer> for WashingBinding {
    type Child = motor::Motor;
    type Events = MotorMap;
    fn submachine(parent: &Washer) -> &::sotu::__private::Submachine<motor::Motor> {
        &parent.motor
    }
    fn submachine_mut(
        parent: &mut Washer,
    ) -> &mut ::sotu::__private::Submachine<motor::Motor> {
        &mut parent.motor
    }
    fn context<'a, 'ctx, 'data: 'ctx>(
        context: &'a mut <Washer as ::sotu::__private::Machine>::Context<'ctx, 'data>,
    ) -> &'a mut <motor::Motor as ::sotu::__private::Machine>::Context<'ctx, 'data> {
        <Washer>::motor_context(context)
    }
    fn exit_point(
        exit_point: <motor::Motor as ::sotu::__private::Machine>::ExitPoint,
    ) -> ::sotu::__private::Target<Washer> {
        <Washer>::after_motor(exit_point)
    }
    fn entry(
        _parent: &mut Washer,
        context: &mut Parts<'_>,
    ) -> ::core::result::Result<(), ::sotu::__private::Never> {
        ::core::result::Result::Ok(<Washer>::lock(context))
    }
    fn exit(
        _parent: &mut Washer,
        _context: &mut Parts<'_>,
    ) -> ::core::result::Result<(), ::sotu::__private::Never> {
        ::core::result::Result::Ok(<Washer>::unlock())
    }
}
#[automatically_derived]
impl ::sotu::__private::Machine for Washer {
    type State = State;
    type CompositeState = ::sotu::__private::Never;
    type Choice = ::sotu::__private::Never;
    type SubmachineEntry = SubmachineEntry;
    type History = ();
    type Event = Input;
    type Context<'ctx, 'data: 'ctx> = Parts<'data>;
    type Effect = ();
    type Error = ::sotu::__private::Never;
    type EntryPoint = ::sotu::__private::Never;
    type ExitPoint = ::sotu::__private::Never;
    fn initial() -> ::sotu::__private::Target<Self> {
        ::core::convert::Into::into(State::Idle)
    }
    fn entry_point(entry_point: Self::EntryPoint) -> ::sotu::__private::Target<Self> {
        match entry_point {}
    }
    fn choice_parent(
        choice: &Self::Choice,
    ) -> ::core::option::Option<Self::CompositeState> {
        match *choice {}
    }
    fn discard_submachine(&mut self, state: &State) {
        match state {
            State::Washing => ::sotu::__private::Submachine::discard(&mut self.motor),
            _ => {
                if true {
                    if !false {
                        {
                            ::core::panicking::panic_fmt(
                                format_args!(
                                    "only a submachine state has a submachine to discard",
                                ),
                            );
                        }
                    }
                }
            }
        }
    }
    fn reset_submachines(&mut self) {
        ::sotu::__private::Submachine::reset(&mut self.motor);
    }
}
#[automatically_derived]
impl ::sotu::__private::blocking::Behavior for Washer {
    fn state_event(
        &mut self,
        state: &mut State,
        event: &Input,
        _context: &mut Parts<'_>,
    ) -> ::core::result::Result<
        ::sotu::__private::Outcome<Self>,
        ::sotu::__private::Never,
    > {
        match state {
            State::Idle => ::core::result::Result::Ok(Self::idle(event)),
            State::Washing => ::core::result::Result::Ok(Self::washing()),
        }
    }
    fn composite_event(
        &mut self,
        composite: ::sotu::__private::Never,
        _event: &Input,
        _context: &mut Parts<'_>,
    ) -> ::core::result::Result<
        ::sotu::__private::Outcome<Self>,
        ::sotu::__private::Never,
    > {
        match composite {}
    }
    fn effect(
        &mut self,
        _effect: (),
        _context: &mut Parts<'_>,
    ) -> ::core::result::Result<(), ::sotu::__private::Never> {
        ::core::result::Result::Ok(())
    }
    fn choice(
        &mut self,
        choice: ::sotu::__private::Never,
        _context: &mut Parts<'_>,
    ) -> ::core::result::Result<
        ::sotu::__private::Target<Self>,
        ::sotu::__private::Never,
    > {
        match choice {}
    }
    fn submachine_dispatch(
        &mut self,
        state: &State,
        event: Input,
        context: &mut Parts<'_>,
    ) -> ::core::result::Result<
        ::sotu::__private::submachine::Dispatched<Self>,
        ::sotu::__private::submachine::DispatchFailure<Self>,
    > {
        match state {
            State::Washing => {
                ::sotu::__private::submachine::blocking::dispatch::<
                    WashingBinding,
                    _,
                >(self, event, context)
            }
            _ => {
                ::core::result::Result::Ok(
                    ::sotu::__private::submachine::Dispatched::Unhandled(event),
                )
            }
        }
    }
    fn submachine_enter(
        &mut self,
        entrance: ::sotu::__private::submachine::Entrance<Self>,
        context: &mut Parts<'_>,
    ) -> ::core::result::Result<
        ::sotu::__private::submachine::Entered<Self>,
        ::sotu::__private::submachine::EnterFailure<Self>,
    > {
        match entrance {
            ::sotu::__private::submachine::Entrance::State(State::Washing) => {
                ::sotu::__private::submachine::blocking::enter::<
                    WashingBinding,
                    _,
                >(self, State::Washing, ::core::option::Option::None, context)
            }
            ::sotu::__private::submachine::Entrance::Entry(
                SubmachineEntry::Washing(entry_point),
            ) => {
                ::sotu::__private::submachine::blocking::enter::<
                    WashingBinding,
                    _,
                >(self, State::Washing, entry_point, context)
            }
            ::sotu::__private::submachine::Entrance::Restored(State::Washing) => {
                ::sotu::__private::submachine::blocking::restore::<
                    WashingBinding,
                    _,
                >(self, State::Washing, context)
            }
            ::sotu::__private::submachine::Entrance::State(state)
            | ::sotu::__private::submachine::Entrance::Restored(state) => {
                ::core::result::Result::Ok(
                    ::sotu::__private::submachine::Entered::State(state),
                )
            }
        }
    }
    fn submachine_exit(
        &mut self,
        state: &State,
        context: &mut Parts<'_>,
    ) -> ::core::result::Result<(), ::sotu::__private::Never> {
        match state {
            State::Washing => {
                ::sotu::__private::submachine::blocking::exit::<
                    WashingBinding,
                    _,
                >(self, context)
            }
            _ => ::core::result::Result::Ok(()),
        }
    }
    fn submachine_completed(&self, state: &State) -> bool {
        match state {
            State::Washing => {
                ::sotu::__private::submachine::blocking::completed::<
                    WashingBinding,
                    Self,
                >(self)
            }
            _ => false,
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
