//! The two lower machines of the nested fixture, as the blocking fixture
//! defines them. An awaitable top machine runs them inline.

pub type Log = Vec<&'static str>;

#[path = "../submachine/nested/inner.rs"]
pub mod inner;
#[path = "../submachine/nested/middle.rs"]
pub mod middle;
