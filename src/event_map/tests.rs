//! Tests of the event map that delegates to `SubEvent`.

use super::{EventMap, Probe, SubEvent};

#[derive(Eq, PartialEq, Debug)]
enum Parent {
    Push(u8),
    Ring,
}

#[derive(Eq, PartialEq, Debug)]
struct Push(u8);

impl SubEvent<Parent> for Push {
    fn project(event: Parent) -> Result<Self, Parent> {
        match event {
            Parent::Push(force) => Ok(Push(force)),
            other => Err(other),
        }
    }

    fn embed(self) -> Parent {
        Parent::Push(self.0)
    }
}

#[test]
fn probe_projects_a_parent_event_that_the_child_accepts() {
    assert_eq!(
        <Probe as EventMap<Parent, Push>>::project(Parent::Push(3)),
        Ok(Push(3))
    );
}

#[test]
fn probe_gives_a_parent_event_that_the_child_refuses_back_unchanged() {
    assert_eq!(
        <Probe as EventMap<Parent, Push>>::project(Parent::Ring),
        Err(Parent::Ring)
    );
}

#[test]
fn probe_embeds_a_child_event_with_the_embed_of_the_child() {
    assert_eq!(
        <Probe as EventMap<Parent, Push>>::embed(Push(9)),
        Parent::Push(9)
    );
}
