use sotu::prelude::*;
struct Lamp<const WATTS: u32>;
enum Log {
    Powered,
}
impl<const WATTS: u32> Lamp<WATTS> {
    fn powered_initial() -> (StateTarget<Self>, Log) {
        (State::on().into(), Log::Powered)
    }
    fn powered() -> Outcome<Self> {
        Super
    }
    fn unpowered() -> Outcome<Self> {
        Super
    }
    fn off() -> Outcome<Self> {
        Handled
    }
    fn on() -> Outcome<Self> {
        Handled
    }
    fn dimmed() -> Outcome<Self> {
        Handled
    }
    fn apply(effect: &Log) {}
}
pub enum State {
    Off {},
    On {},
    Dimmed {},
}
impl State {
    pub fn off() -> Self {
        Self::Off {}
    }
    pub fn on() -> Self {
        Self::On {}
    }
    pub fn dimmed() -> Self {
        Self::Dimmed {}
    }
}
pub enum Superstate {
    Powered {},
    Unpowered {},
}
impl Superstate {
    pub fn powered<const WATTS: u32>() -> ::sotu::StateTarget<Lamp<WATTS>> {
        let target = Lamp::<WATTS>::powered_initial().0;
        let is_inside = ::sotu::private::names_node_below(&target, 1usize)
            && #[allow(non_exhaustive_omitted_patterns)]
            match ::sotu::StateTarget::leaf(&target) {
                State::On { .. } | State::Dimmed { .. } => true,
                _ => false,
            };
        if true {
            if !is_inside {
                {
                    ::core::panicking::panic_fmt(
                        format_args!(
                            "initial transition to a target outside its composite",
                        ),
                    );
                }
            }
        }
        if is_inside {
            ::sotu::private::composite_target::<
                Lamp<WATTS>,
            >(::sotu::StateTarget::into_leaf(target), 1usize)
        } else {
            ::sotu::StateTarget::new(::sotu::StateTarget::into_leaf(target))
        }
    }
    pub fn unpowered<const WATTS: u32>() -> ::sotu::StateTarget<Lamp<WATTS>> {
        ::sotu::private::composite_target::<
            Lamp<WATTS>,
        >(
            ::sotu::StateTarget::into_leaf(
                ::core::convert::Into::<
                    ::sotu::StateTarget<Lamp<WATTS>>,
                >::into(State::off()),
            ),
            1usize,
        )
    }
}
impl<const WATTS: u32> ::sotu::Machine for Lamp<WATTS> {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = Log;
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::off())
    }
}
impl<const WATTS: u32> ::core::convert::From<State>
for ::sotu::StateTarget<Lamp<WATTS>> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl<const WATTS: u32> ::core::convert::From<State> for ::sotu::Target<Lamp<WATTS>> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl<const WATTS: u32> ::sotu::blocking::IntoStateMachine for Lamp<WATTS> {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = Superstate where Self: 'sub;
    fn call_effect<'ctx, 'data: 'ctx>(&mut self, effect: &Log, _context: &mut ()) {
        Lamp::<WATTS>::apply(effect)
    }
}
impl<const WATTS: u32> ::sotu::blocking::State<Lamp<WATTS>> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp<WATTS>,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Lamp<WATTS>> {
        match self {
            State::Off {} => Lamp::<WATTS>::off(),
            State::On {} => Lamp::<WATTS>::on(),
            State::Dimmed {} => Lamp::<WATTS>::dimmed(),
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate> {
        match self {
            State::Off {} => ::core::option::Option::Some(Superstate::Unpowered {}),
            State::On {} => ::core::option::Option::Some(Superstate::Powered {}),
            State::Dimmed {} => ::core::option::Option::Some(Superstate::Powered {}),
        }
    }
}
impl<const WATTS: u32> ::sotu::blocking::Superstate<Lamp<WATTS>> for Superstate {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp<WATTS>,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Lamp<WATTS>> {
        match self {
            Superstate::Powered {} => Lamp::<WATTS>::powered(),
            Superstate::Unpowered {} => Lamp::<WATTS>::unpowered(),
        }
    }
    fn initial_effect(
        &self,
    ) -> ::core::option::Option<<Lamp<WATTS> as ::sotu::Machine>::Effect> {
        match self {
            Superstate::Powered { .. } => {
                ::core::option::Option::Some(Lamp::<WATTS>::powered_initial().1)
            }
            _ => ::core::option::Option::None,
        }
    }
    fn superstate(&mut self) -> ::core::option::Option<Superstate> {
        match self {
            Superstate::Powered {} => ::core::option::Option::None,
            Superstate::Unpowered {} => ::core::option::Option::None,
        }
    }
    fn same_state(&self, other: &Superstate) -> bool {
        match (self, other) {
            (Superstate::Powered { .. }, Superstate::Powered { .. }) => true,
            (Superstate::Unpowered { .. }, Superstate::Unpowered { .. }) => true,
            _ => false,
        }
    }
}
impl<const WATTS: u32> ::sotu::private::Submachine for Lamp<WATTS> {
    type Event = ();
    type Mode = ::sotu::private::Blocking;
    type EntryPoint = ::core::convert::Infallible;
    fn __enter(
        entry_point: Self::EntryPoint,
    ) -> (::sotu::StateTarget<Self>, Self::Effect) {
        match entry_point {}
    }
    fn __superstate_initial_entries<'sub>(
        superstate: &::sotu::private::SubmachineSuperstate<'sub, Self>,
    ) -> <Self::Mounts as ::sotu::private::Mounts<Self>>::Entries
    where
        Self: 'sub,
    {
        <<Self as ::sotu::blocking::IntoStateMachine>::Superstate<
            'sub,
        > as ::sotu::blocking::Superstate<Self>>::__initial_entries(superstate)
    }
}
impl<const WATTS: u32> ::sotu::private::BlockingSubmachine for Lamp<WATTS> {}
impl<const WATTS: u32> ::sotu::private::ExitPointlessSubmachine for Lamp<WATTS> {}
fn main() {}
