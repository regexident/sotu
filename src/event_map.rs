// sotu[related submachine.events]
/// A child event type that a parent event type can convert to and from.
///
/// A submachine receives the events of its parent. [`SubEvent::project`] turns
/// an event of the parent type `P` into an event of the child type, and
/// [`SubEvent::embed`] turns a child event back into the parent type. Both
/// move the event, so an event type does not need `Clone` or `Copy`.
///
/// If `project` returns `Err(event)`, then `event` is the unchanged parent
/// value. The caller can then offer it to another receiver. For every child
/// event `child`, `Self::project(child.embed())` returns `Ok` with the value
/// of `child`.
///
/// The `Event` derive of this crate implements `SubEvent<P>` for every parent
/// type `P` that implements [`Carries`](crate::Carries) for each field type of
/// the child enum. A child crate can offer this implementation without any
/// knowledge of its parents. A parent type that carries each field type of the
/// child enum cannot add its own `SubEvent` implementation for the child enum,
/// because it would overlap with the generated one. A parent that needs a
/// different conversion writes an [`EventMap`] instead.
pub trait SubEvent<P>: Sized {
    /// Returns the child event that the parent event `event` holds.
    ///
    /// Otherwise, returns `event` unchanged.
    fn project(event: P) -> Result<Self, P>;

    /// Returns the parent event that holds this child event.
    fn embed(self) -> P;
}

// sotu[related submachine.events]
/// The conversion of events between a parent type `P` and a child type `C`.
///
/// A parent names an event map for each of its submachine states, as the type
/// [`Binding::Events`](crate::submachine::blocking::Binding::Events). The map
/// has the same two functions as [`SubEvent`], but it is a separate type, so the
/// parent crate can write it for a child enum that the parent crate does not
/// own. [`Probe`] is the map that uses the [`SubEvent`] implementation of the
/// child.
///
/// If `project` returns `Err(event)`, then `event` is the unchanged parent
/// value. For every child event `child`, `Self::project(Self::embed(child))`
/// returns `Ok` with the value of `child`.
///
/// # Examples
///
/// A map that knows both enums converts them with one `match`.
///
/// ```
/// use sotu::EventMap;
///
/// #[derive(Eq, PartialEq, Debug)]
/// enum Parent {
///     Open,
///     Close,
///     Ring,
/// }
///
/// #[derive(Eq, PartialEq, Debug)]
/// enum Child {
///     Push,
///     Pull,
/// }
///
/// struct DoorMap;
///
/// impl EventMap<Parent, Child> for DoorMap {
///     fn project(event: Parent) -> Result<Child, Parent> {
///         match event {
///             Parent::Open => Ok(Child::Push),
///             Parent::Close => Ok(Child::Pull),
///             other => Err(other),
///         }
///     }
///
///     fn embed(event: Child) -> Parent {
///         match event {
///             Child::Push => Parent::Open,
///             Child::Pull => Parent::Close,
///         }
///     }
/// }
///
/// assert_eq!(DoorMap::project(Parent::Close), Ok(Child::Pull));
/// assert_eq!(DoorMap::project(Parent::Ring), Err(Parent::Ring));
/// assert_eq!(DoorMap::embed(Child::Push), Parent::Open);
/// ```
pub trait EventMap<P, C> {
    /// Returns the child event that the parent event `event` holds.
    ///
    /// Otherwise, returns `event` unchanged.
    fn project(event: P) -> Result<C, P>;

    /// Returns the parent event that holds the child event `event`.
    fn embed(event: C) -> P;
}

// sotu[related submachine.events]
/// The event map that uses the [`SubEvent`] implementation of the child.
///
/// A parent that names `Probe` as the event map of a submachine state converts
/// events with the `SubEvent` implementation of the child. For a child that
/// derives `Event`, `Probe` tries each field type of the child enum in turn, so
/// its cost grows with the number of variants of the child.
#[derive(Default, Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct Probe;

impl<P, C: SubEvent<P>> EventMap<P, C> for Probe {
    fn project(event: P) -> Result<C, P> {
        C::project(event)
    }

    fn embed(event: C) -> P {
        event.embed()
    }
}

#[cfg(test)]
mod tests;
