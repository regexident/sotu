//! Tests of the impls that `#[derive(Event)]` generates.

#![cfg(feature = "macros")]

use sotu::prelude::*;
use sotu::{Carries, EventMap, Probe, SubEvent};

#[derive(Eq, PartialEq, Debug)]
struct Start(u8);

#[derive(Eq, PartialEq, Debug)]
struct Stop(bool);

#[derive(Eq, PartialEq, Debug, Event)]
enum Command {
    Start(Start),
    Stop(Stop),
    Count(u32),
}

#[derive(Eq, PartialEq, Debug, Event)]
enum Single {
    Only(Start),
}

#[derive(Eq, PartialEq, Debug, Event)]
enum Batch<'a, T: Clone>
where
    T: Copy,
{
    Many(Vec<T>),
    Name(&'a str),
}

#[test]
fn extract_returns_the_payload_of_the_matching_variant() {
    assert_eq!(
        Carries::<Start>::extract(Command::Start(Start(7))),
        Ok(Start(7))
    );
    assert_eq!(
        Carries::<Stop>::extract(Command::Stop(Stop(true))),
        Ok(Stop(true))
    );
    assert_eq!(Carries::<u32>::extract(Command::Count(9)), Ok(9));
}

#[test]
fn extract_gives_the_unchanged_value_back_for_every_other_type() {
    assert_eq!(
        Carries::<Stop>::extract(Command::Start(Start(7))),
        Err(Command::Start(Start(7)))
    );
    assert_eq!(
        Carries::<u32>::extract(Command::Start(Start(7))),
        Err(Command::Start(Start(7)))
    );
    assert_eq!(
        Carries::<Start>::extract(Command::Stop(Stop(true))),
        Err(Command::Stop(Stop(true)))
    );
    assert_eq!(
        Carries::<u32>::extract(Command::Stop(Stop(true))),
        Err(Command::Stop(Stop(true)))
    );
    assert_eq!(
        Carries::<Start>::extract(Command::Count(9)),
        Err(Command::Count(9))
    );
    assert_eq!(
        Carries::<Stop>::extract(Command::Count(9)),
        Err(Command::Count(9))
    );
}

#[test]
fn from_makes_the_variant_that_holds_the_payload() {
    assert_eq!(Command::from(Start(7)), Command::Start(Start(7)));
    assert_eq!(Command::from(Stop(true)), Command::Stop(Stop(true)));
    assert_eq!(Command::from(9_u32), Command::Count(9));
}

#[test]
fn extract_undoes_from() {
    let command = Command::from(Stop(false));

    assert_eq!(Carries::<Stop>::extract(command), Ok(Stop(false)));
}

#[test]
fn enum_with_one_variant_extracts_its_payload() {
    assert_eq!(Single::from(Start(3)), Single::Only(Start(3)));
    assert_eq!(
        Carries::<Start>::extract(Single::Only(Start(3))),
        Ok(Start(3))
    );
}

#[test]
fn generic_enum_with_a_lifetime_and_a_bound_converts_both_ways() {
    let many: Batch<'_, u8> = Batch::from(vec![1, 2]);
    let name: Batch<'_, u8> = Batch::from("door");

    assert_eq!(many, Batch::Many(vec![1, 2]));
    assert_eq!(name, Batch::Name("door"));
    assert_eq!(Carries::<Vec<u8>>::extract(many), Ok(vec![1, 2]));
    assert_eq!(Carries::<&str>::extract(name), Ok("door"));
    assert_eq!(
        Carries::<&str>::extract(Batch::<u8>::Many(vec![3])),
        Err(Batch::Many(vec![3]))
    );
}

// MARK: Sub event

/// A payload type of the parent that the child does not carry. It has no
/// `Clone`, so a conversion that copied it would not compile.
#[derive(Eq, PartialEq, Debug)]
struct Bell(&'static str);

/// A parent that carries every payload type of `Command`, in another order,
/// and two types of its own.
#[derive(Eq, PartialEq, Debug, Event)]
enum Wide {
    Count(u32),
    Bell(Bell),
    Stop(Stop),
    Flag(bool),
    Start(Start),
}

#[derive(Eq, PartialEq, Debug, Event)]
enum Silent {}

#[test]
fn project_returns_the_child_variant_for_each_payload_type_of_the_child() {
    assert_eq!(
        <Command as SubEvent<Wide>>::project(Wide::Start(Start(7))),
        Ok(Command::Start(Start(7)))
    );
    assert_eq!(
        <Command as SubEvent<Wide>>::project(Wide::Stop(Stop(true))),
        Ok(Command::Stop(Stop(true)))
    );
    assert_eq!(
        <Command as SubEvent<Wide>>::project(Wide::Count(9)),
        Ok(Command::Count(9))
    );
}

#[test]
fn project_returns_a_parent_only_event_unchanged() {
    assert_eq!(
        <Command as SubEvent<Wide>>::project(Wide::Bell(Bell("ring"))),
        Err(Wide::Bell(Bell("ring")))
    );
    assert_eq!(
        <Command as SubEvent<Wide>>::project(Wide::Flag(true)),
        Err(Wide::Flag(true))
    );
}

#[test]
fn embed_restores_the_parent_event_that_project_took_apart() {
    let start = <Command as SubEvent<Wide>>::project(Wide::Start(Start(7)));
    let stop = <Command as SubEvent<Wide>>::project(Wide::Stop(Stop(false)));
    let count = <Command as SubEvent<Wide>>::project(Wide::Count(9));

    assert_eq!(start.map(SubEvent::embed), Ok(Wide::Start(Start(7))));
    assert_eq!(stop.map(SubEvent::embed), Ok(Wide::Stop(Stop(false))));
    assert_eq!(count.map(SubEvent::embed), Ok(Wide::Count(9)));
}

#[test]
fn project_restores_the_child_event_that_embed_converted() {
    let start: Wide = Command::Start(Start(7)).embed();
    let stop: Wide = Command::Stop(Stop(true)).embed();
    let count: Wide = Command::Count(9).embed();

    assert_eq!(start, Wide::Start(Start(7)));
    assert_eq!(stop, Wide::Stop(Stop(true)));
    assert_eq!(count, Wide::Count(9));
    assert_eq!(
        <Command as SubEvent<Wide>>::project(start),
        Ok(Command::Start(Start(7)))
    );
    assert_eq!(
        <Command as SubEvent<Wide>>::project(stop),
        Ok(Command::Stop(Stop(true)))
    );
    assert_eq!(
        <Command as SubEvent<Wide>>::project(count),
        Ok(Command::Count(9))
    );
}

#[test]
fn child_without_variants_projects_nothing() {
    assert_eq!(
        <Silent as SubEvent<Wide>>::project(Wide::Count(9)),
        Err(Wide::Count(9))
    );
    assert_eq!(
        <Silent as SubEvent<Wide>>::project(Wide::Bell(Bell("ring"))),
        Err(Wide::Bell(Bell("ring")))
    );
}

#[derive(Eq, PartialEq, Debug, Event)]
enum Host<'a> {
    Many(Vec<u8>),
    Name(&'a str),
    Flag(bool),
}

#[test]
fn generic_child_projects_from_a_parent_with_a_lifetime() {
    let many = <Batch<'_, u8> as SubEvent<Host<'_>>>::project(Host::Many(vec![1, 2]));
    let name = <Batch<'_, u8> as SubEvent<Host<'_>>>::project(Host::Name("door"));
    let flag = <Batch<'_, u8> as SubEvent<Host<'_>>>::project(Host::Flag(true));

    assert_eq!(many, Ok(Batch::Many(vec![1, 2])));
    assert_eq!(name, Ok(Batch::Name("door")));
    assert_eq!(flag, Err(Host::Flag(true)));
    assert_eq!(
        <Batch<'_, u8> as SubEvent<Host<'_>>>::embed(Batch::Many(vec![3])),
        Host::Many(vec![3])
    );
}

#[test]
fn probe_projects_and_embeds_through_the_sub_event_of_the_child() {
    assert_eq!(
        <Probe as EventMap<Wide, Command>>::project(Wide::Stop(Stop(true))),
        Ok(Command::Stop(Stop(true)))
    );
    assert_eq!(
        <Probe as EventMap<Wide, Command>>::project(Wide::Bell(Bell("ring"))),
        Err(Wide::Bell(Bell("ring")))
    );
    assert_eq!(
        <Probe as EventMap<Wide, Command>>::embed(Command::Count(9)),
        Wide::Count(9)
    );
}
