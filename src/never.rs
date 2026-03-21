/// A type without values.
///
/// A machine uses `Never` for each feature it does not have. A machine with
/// the error type `Never` has no failure path, because no value of the type
/// exists to return. A machine with `Never` as its `CompositeState` has no
/// composite states.
///
/// The standard `!` type is not available on stable Rust, so this enum has
/// the same role.
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Debug)]
pub enum Never {}
