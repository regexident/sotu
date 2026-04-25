//! Tests of the impls that `#[derive(Event)]` generates.

#![cfg(feature = "macros")]

use sotu::Carries;
use sotu::prelude::*;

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
