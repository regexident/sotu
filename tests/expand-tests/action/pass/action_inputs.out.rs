use sotu::prelude::*;
pub struct Probe {
    pub seen: u32,
}
#[automatically_derived]
impl ::core::default::Default for Probe {
    #[inline]
    fn default() -> Probe {
        Probe {
            seen: ::core::default::Default::default(),
        }
    }
}
impl Probe {
    fn measuring(&mut self, first: &mut u32, second: &mut u32) -> Outcome<Self> {
        self.seen += *first + *second;
        Transition(State::idle().into(), ())
    }
    fn idle() -> Outcome<Self> {
        Handled
    }
    fn prepare(second: &mut u32, first: &u32) {
        *second += *first;
    }
    fn prepare_nothing() {}
    fn sample(&mut self, second: &u32) {
        self.seen += *second;
    }
}
pub enum State {
    Measuring { first: u32, second: u32 },
    Idle {},
}
impl State {
    pub fn measuring(first: u32, second: u32) -> Self {
        Self::Measuring { first, second }
    }
    pub fn idle() -> Self {
        Self::Idle {}
    }
}
impl ::sotu::Machine for Probe {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::measuring(1, 2))
    }
}
impl ::core::convert::From<State> for ::sotu::StateTarget<Probe> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<State> for ::sotu::Target<Probe> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Probe {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = () where Self: 'sub;
}
impl ::sotu::blocking::State<Probe> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Probe,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Probe> {
        match self {
            State::Measuring { first, second } => {
                Probe::measuring(shared_storage, first, second)
            }
            State::Idle {} => Probe::idle(),
        }
    }
    fn call_entry_action<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Probe,
        _context: &mut (),
    ) {
        match self {
            State::Measuring { second, first } => Probe::prepare(second, first),
            State::Idle {} => Probe::prepare_nothing(),
        }
    }
    fn call_exit_action<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Probe,
        _context: &mut (),
    ) {
        match self {
            State::Measuring { second, .. } => Probe::sample(shared_storage, second),
            State::Idle {} => {}
        }
    }
}
impl ::sotu::private::Submachine for Probe {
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
impl ::sotu::private::BlockingSubmachine for Probe {}
impl ::sotu::private::ExitPointlessSubmachine for Probe {}
mod no_receiver {
    use sotu::prelude::*;
    pub struct Silent;
    #[automatically_derived]
    impl ::core::default::Default for Silent {
        #[inline]
        fn default() -> Silent {
            Silent {}
        }
    }
    impl Silent {
        fn only(count: &mut u32) -> Outcome<Self> {
            *count += 1;
            Handled
        }
        fn bump(count: &mut u32) {
            *count += 1;
        }
    }
    pub enum State {
        Only { count: u32 },
    }
    impl State {
        pub fn only(count: u32) -> Self {
            Self::Only { count }
        }
    }
    impl ::sotu::Machine for Silent {
        type State = State;
        type ExitPoint = ::core::convert::Infallible;
        type Effect = ();
        type Mounts = ();
        fn initial() -> ::sotu::StateTarget<Self> {
            ::core::convert::Into::into(State::only(0))
        }
    }
    impl ::core::convert::From<State> for ::sotu::StateTarget<Silent> {
        fn from(leaf: State) -> Self {
            ::sotu::StateTarget::new(leaf)
        }
    }
    impl ::core::convert::From<State> for ::sotu::Target<Silent> {
        fn from(leaf: State) -> Self {
            ::sotu::Target::State(::sotu::StateTarget::new(leaf))
        }
    }
    impl ::sotu::blocking::IntoStateMachine for Silent {
        type Event = ();
        type Context<'ctx, 'data: 'ctx> = ();
        type Superstate<'sub> = () where Self: 'sub;
    }
    impl ::sotu::blocking::State<Silent> for State {
        fn call_handler<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Silent,
            _event: &(),
            _context: &mut (),
        ) -> ::sotu::Outcome<Silent> {
            match self {
                State::Only { count } => Silent::only(count),
            }
        }
        fn call_entry_action<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Silent,
            _context: &mut (),
        ) {
            match self {
                State::Only { count } => Silent::bump(count),
            }
        }
        fn call_exit_action<'ctx, 'data: 'ctx>(
            &mut self,
            _shared_storage: &mut Silent,
            _context: &mut (),
        ) {
            match self {
                State::Only { count } => Silent::bump(count),
            }
        }
    }
    impl ::sotu::private::Submachine for Silent {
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
    impl ::sotu::private::BlockingSubmachine for Silent {}
    impl ::sotu::private::ExitPointlessSubmachine for Silent {}
}
fn main() {
    let mut probe = Probe::default().state_machine();
    let mut silent = no_receiver::Silent.state_machine();
    probe.step(&mut ());
    silent.step(&mut ());
    match (&probe.seen, &7) {
        (left_val, right_val) => {
            if !(*left_val == *right_val) {
                let kind = ::core::panicking::AssertKind::Eq;
                ::core::panicking::assert_failed(
                    kind,
                    &*left_val,
                    &*right_val,
                    ::core::option::Option::None,
                );
            }
        }
    };
}
