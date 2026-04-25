// sotu[related submachine.events]
/// A type that holds a value of type `T` and can give the value back.
///
/// An event enum implements `Carries<T>` for each type of event that it holds.
/// [`Carries::extract`] is the inverse of [`From::from`]. If `extract` returns
/// `Ok(payload)`, the value is the one that `Self::from(payload)` makes. If it
/// returns `Err(event)`, then `event` is the unchanged value, so that the
/// caller can try another type.
///
/// The `Event` derive of this crate writes this trait for every field type of
/// an event enum. A hand-written event enum implements it in the same way.
///
/// # Examples
///
/// ```
/// use sotu::Carries;
///
/// #[derive(Eq, PartialEq, Debug)]
/// enum Command {
///     Start(u8),
///     Stop(bool),
/// }
///
/// impl From<u8> for Command {
///     fn from(payload: u8) -> Self {
///         Command::Start(payload)
///     }
/// }
///
/// impl Carries<u8> for Command {
///     fn extract(self) -> Result<u8, Self> {
///         match self {
///             Command::Start(payload) => Ok(payload),
///             other => Err(other),
///         }
///     }
/// }
///
/// assert_eq!(Carries::<u8>::extract(Command::Start(3)), Ok(3));
/// assert_eq!(Carries::<u8>::extract(Command::Stop(true)), Err(Command::Stop(true)));
/// ```
pub trait Carries<T>: From<T> {
    /// Returns the payload of type `T` if the value holds one.
    ///
    /// Otherwise, returns the value unchanged.
    fn extract(self) -> Result<T, Self>;
}
