use sotu::prelude::*;
pub struct Tagged<'ctx, 'data, 'a> {
    pub output: &'ctx mut Vec<&'data str>,
    pub tag: &'a str,
}
pub struct Tagger<'a> {
    pub tag: &'a str,
}
impl<'a> Tagger<'a> {
    fn tagging(&mut self, context: &mut Tagged<'_, '_, 'a>) -> Outcome<Self> {
        if context.tag == self.tag {
            context.output.push("match");
        }
        Handled
    }
}
pub enum State {
    Tagging {},
}
impl State {
    pub fn tagging() -> Self {
        Self::Tagging {}
    }
}
impl<'a> ::sotu::Machine for Tagger<'a> {
    type State = State;
    type ExitPoint = ::core::convert::Infallible;
    type Effect = ();
    type Mounts = ();
    fn initial() -> ::sotu::StateTarget<Self> {
        ::core::convert::Into::into(State::tagging())
    }
}
impl<'a> ::core::convert::From<State> for ::sotu::StateTarget<Tagger<'a>> {
    fn from(leaf: State) -> Self {
        ::sotu::StateTarget::new(leaf)
    }
}
impl<'a> ::core::convert::From<State> for ::sotu::Target<Tagger<'a>> {
    fn from(leaf: State) -> Self {
        ::sotu::Target::State(::sotu::StateTarget::new(leaf))
    }
}
impl<'a> ::sotu::blocking::IntoStateMachine for Tagger<'a> {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = Tagged<'ctx, 'data, 'a>;
    type Superstate<'sub> = () where Self: 'sub;
}
impl<'a> ::sotu::blocking::State<Tagger<'a>> for State {
    fn call_handler<'ctx, 'data: 'ctx>(
        &mut self,
        shared_storage: &mut Tagger<'a>,
        _event: &(),
        context: &mut Tagged<'ctx, 'data, 'a>,
    ) -> ::sotu::Outcome<Tagger<'a>> {
        match self {
            State::Tagging {} => Tagger::<'a>::tagging(shared_storage, context),
        }
    }
}
impl<'a> ::sotu::private::Submachine for Tagger<'a> {
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = Tagged<'ctx, 'data, 'a>;
    type Superstate<'sub> = () where Self: 'sub;
    type EntryPoint = ::core::convert::Infallible;
    fn __enter(
        entry_point: Self::EntryPoint,
    ) -> (::sotu::StateTarget<Self>, Self::Effect) {
        match entry_point {}
    }
    fn __superstate_initial_entries<'sub>(
        superstate: &Self::Superstate<'sub>,
    ) -> <Self::Mounts as ::sotu::private::Mounts<Self>>::Entries
    where
        Self: 'sub,
    {
        <Self::Superstate<
            'sub,
        > as ::sotu::blocking::Superstate<Self>>::__initial_entries(superstate)
    }
}
impl<'a> ::sotu::private::BlockingSubmachine for Tagger<'a> {}
impl<'a> ::sotu::private::ExitPointlessSubmachine for Tagger<'a> {}
fn main() {
    let tag = String::from("tag");
    let mut lines = Vec::new();
    let mut context = Tagged {
        output: &mut lines,
        tag: &tag,
    };
    let mut machine = Tagger { tag: &tag }.state_machine();
    machine.step(&mut context);
}
