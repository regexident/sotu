use crate::{Machine, Never, StateKind, StateNode, Submachine, Target};

// MARK: Machine

#[derive(PartialEq, Debug)]
enum Leaf {
    Idle,
    Busy,
}

impl StateNode<Bottom> for Leaf {
    fn parent(&self) -> Option<Never> {
        None
    }

    fn kind(&self) -> StateKind {
        StateKind::Simple
    }
}

/// A machine without submachine states and with data that is not the default
/// of its type.
struct Bottom {
    marker: u8,
}

impl Default for Bottom {
    fn default() -> Self {
        Self { marker: 7 }
    }
}

impl Machine for Bottom {
    type State = Leaf;
    type CompositeState = Never;
    type Choice = Never;
    type SubmachineEntry = Never;
    type History = ();
    type Event = ();
    type Context<'ctx, 'data: 'ctx> = ();
    type Effect = Never;
    type Error = Never;
    type EntryPoint = Never;
    type ExitPoint = Never;

    fn initial() -> Target<Self> {
        Target::state(Leaf::Idle)
    }

    fn entry_point(entry_point: Never) -> Target<Self> {
        match entry_point {}
    }

    fn choice_parent(choice: &Never) -> Option<Never> {
        match *choice {}
    }
}

// MARK: Construction and access

#[test]
fn a_new_child_has_no_leaf_and_a_resumed_child_has_the_given_leaf() {
    let new = Submachine::new(Bottom::default());
    let resumed = Submachine::resume(Bottom::default(), Leaf::Busy);

    assert_eq!(new.state(), None);
    assert_eq!(resumed.state(), Some(&Leaf::Busy));
}

#[test]
fn default_child_wraps_default_data_and_gives_it_back_after_a_change() {
    let mut child = Submachine::<Bottom>::default();

    assert_eq!(child.state(), None);
    assert_eq!(child.marker, 7);

    child.marker = 9;

    assert_eq!(child.into_inner().marker, 9);
}
