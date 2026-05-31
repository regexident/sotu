use sotu::prelude::*;
struct Start(u8);
struct Stop;
enum Command {
    Start(Start),
    Stop(Stop),
}
#[automatically_derived]
impl ::core::convert::From<Start> for Command {
    fn from(payload: Start) -> Self {
        Self::Start(payload)
    }
}
#[automatically_derived]
impl ::sotu::__private::Carries<Start> for Command {
    fn extract(self) -> ::core::result::Result<Start, Self> {
        match self {
            Self::Start(payload) => ::core::result::Result::Ok(payload),
            #[allow(unreachable_patterns)]
            other => ::core::result::Result::Err(other),
        }
    }
}
#[automatically_derived]
impl ::core::convert::From<Stop> for Command {
    fn from(payload: Stop) -> Self {
        Self::Stop(payload)
    }
}
#[automatically_derived]
impl ::sotu::__private::Carries<Stop> for Command {
    fn extract(self) -> ::core::result::Result<Stop, Self> {
        match self {
            Self::Stop(payload) => ::core::result::Result::Ok(payload),
            #[allow(unreachable_patterns)]
            other => ::core::result::Result::Err(other),
        }
    }
}
fn main() {}
