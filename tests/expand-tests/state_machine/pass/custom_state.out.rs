use sotu::prelude::*;
pub enum Light {
    Off {},
    On { level: u8 },
}
pub struct Lamp;
impl Lamp {
    fn off() -> Outcome<Self> {
        Transition(Light::On { level: 3 }.into(), ())
    }
    fn on(level: &mut u8) -> Outcome<Self> {
        *level += 1;
        Handled
    }
}
impl ::sotu::Machine for Lamp {
    type State = Light;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(Light::Off {})
    }
}
impl ::core::convert::From<Light> for ::sotu::StateTarget<Lamp> {
    fn from(leaf: Light) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl ::core::convert::From<Light> for ::sotu::Target<Lamp> {
    fn from(leaf: Light) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl ::sotu::blocking::IntoStateMachine for Lamp {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Superstate<'sub> = () where Self: 'sub;
}
impl ::sotu::blocking::State<Lamp> for Light {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        _shared_storage: &mut Lamp,
        _event: &(),
        _context: &mut (),
    ) -> ::sotu::Outcome<Lamp> {
        match self {
            Light::Off {} => Lamp::off(),
            Light::On { level } => Lamp::on(level),
        }
    }
}
impl ::sotu::private::Submachine for Lamp {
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
impl ::sotu::private::BlockingSubmachine for Lamp {}
impl ::sotu::private::ExitPointlessSubmachine for Lamp {}
fn main() {
    let mut machine = Lamp.state_machine();
    machine.step(&mut ());
}
