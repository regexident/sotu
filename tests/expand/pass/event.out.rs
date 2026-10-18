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
#[automatically_derived]
impl<__SotuParent> ::sotu::__private::SubEvent<__SotuParent> for Command
where
    __SotuParent: ::sotu::__private::Carries<Start>,
    __SotuParent: ::sotu::__private::Carries<Stop>,
{
    fn project(event: __SotuParent) -> ::core::result::Result<Self, __SotuParent> {
        let event = match <__SotuParent as ::sotu::__private::Carries<
            Start,
        >>::extract(event) {
            ::core::result::Result::Ok(payload) => {
                return ::core::result::Result::Ok(Self::Start(payload));
            }
            ::core::result::Result::Err(event) => event,
        };
        let event = match <__SotuParent as ::sotu::__private::Carries<
            Stop,
        >>::extract(event) {
            ::core::result::Result::Ok(payload) => {
                return ::core::result::Result::Ok(Self::Stop(payload));
            }
            ::core::result::Result::Err(event) => event,
        };
        ::core::result::Result::Err(event)
    }
    fn embed(self) -> __SotuParent {
        match self {
            Self::Start(payload) => {
                <__SotuParent as ::core::convert::From<Start>>::from(payload)
            }
            Self::Stop(payload) => {
                <__SotuParent as ::core::convert::From<Stop>>::from(payload)
            }
        }
    }
}
fn main() {}
