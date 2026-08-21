use crate::{Machine, Outcome, Target};

// uml[impl sm.trans.traversal-duration]
/// The functions of a machine that the awaitable engine calls.
///
/// A type that implements `Behavior` is a [`Machine`] with the code that runs
/// when the engine enters a state or runs the effect of a transition. Each
/// function receives the machine itself, so it can read and change the data of
/// the machine, and the context of the call.
///
/// The functions are `async fn`, so a function can suspend. A function that
/// does not need to suspend returns without an `.await`. The engine calls the
/// functions in the same order as the blocking engine does, and it awaits each
/// function before it calls the next one. The functions that name a place in
/// the hierarchy, such as [`Machine::initial`], are not `async`, because they
/// run no behavior.
///
/// Each function returns a `Result` with the error type [`Machine::Error`].
/// If a function returns an error, the engine stops the step at once and calls
/// no further function of the machine, except [`Behavior::recovery`] and the
/// functions that run after it. A machine with the error type
/// [`Never`](crate::Never) cannot fail, and the engine has no failure path
/// for it.
///
/// An implementation names the two lifetimes of the context type in each
/// function that receives a context. The compiler rejects the elided form
/// `Self::Context<'_, '_>` and the concrete type of the context in the
/// signature of an `async fn` of an implementation. Write the function in this
/// form:
///
/// ```plain
/// async fn state_entry<'ctx, 'data: 'ctx>(
///     &mut self,
///     state: &mut Self::State,
///     context: &mut Self::Context<'ctx, 'data>,
/// ) -> Result<(), Self::Error>
/// ```
///
/// The futures that the functions return carry no `Send` bound. Code that is
/// generic over `Behavior` cannot require that a future is `Send`. For a
/// concrete machine, the compiler finds out whether the future of a step is
/// `Send` from the futures of the functions of this machine.
// The lint asks for `Send` bounds in the signatures of a public trait. The
// bound would exclude the machines that run on a single-threaded executor
// and hold values that are not `Send`. The text above documents the missing
// bound.
#[allow(async_fn_in_trait)]
pub trait Behavior: Machine {
    /// Handles `event` in the leaf state `state`.
    ///
    /// The engine calls this function first when it selects a transition. The
    /// return value tells what the state does with the event. If it is
    /// [`Outcome::Unhandled`], the engine calls the function of the next
    /// containing composite state.
    ///
    /// The function receives the event by reference, because the engine keeps
    /// the event until the selection ends.
    ///
    /// The engine does not call this function if the leaf state is a final
    /// state, because a final state has no outgoing transition. The event goes
    /// to the containing composite state at once.
    async fn state_event(
        &mut self,
        state: &mut Self::State,
        event: &Self::Event,
        context: &mut Self::Context<'_, '_>,
    ) -> Result<Outcome<Self>, Self::Error>;

    /// Handles `event` in the composite state `composite`.
    ///
    /// The engine calls this function if the leaf state and each composite
    /// state inside `composite` returned [`Outcome::Unhandled`]. Its other
    /// rules are the rules of [`Behavior::state_event`].
    async fn composite_event(
        &mut self,
        composite: Self::CompositeState,
        event: &Self::Event,
        context: &mut Self::Context<'_, '_>,
    ) -> Result<Outcome<Self>, Self::Error>;

    /// Runs the entry behavior of the leaf state `state`.
    ///
    /// The engine makes `state` the active leaf before it calls this function.
    /// The default entry behavior does nothing.
    async fn state_entry(
        &mut self,
        _state: &mut Self::State,
        _context: &mut Self::Context<'_, '_>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    /// Runs the entry behavior of the composite state `composite`.
    ///
    /// The default entry behavior does nothing.
    async fn composite_entry(
        &mut self,
        _composite: Self::CompositeState,
        _context: &mut Self::Context<'_, '_>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    /// Runs the exit behavior of the leaf state `state`.
    ///
    /// The engine calls this function before it exits the composite states
    /// that contain `state`. It drops `state` after this function returns. The
    /// default exit behavior does nothing.
    async fn state_exit(
        &mut self,
        _state: &mut Self::State,
        _context: &mut Self::Context<'_, '_>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    /// Runs the exit behavior of the composite state `composite`.
    ///
    /// The engine calls this function after the exit behavior of each state
    /// that is active inside `composite`. The default exit behavior does
    /// nothing.
    async fn composite_exit(
        &mut self,
        _composite: Self::CompositeState,
        _context: &mut Self::Context<'_, '_>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    /// Answers the completion event of the leaf state `state`.
    ///
    /// The engine calls this function once, right after the entry behavior of
    /// `state` returned and `state` is the active leaf. The completion event
    /// of `state` is consumed by this call. The engine does not raise it again
    /// while `state` stays active.
    ///
    /// The completion function of a state is the guard and the target of its
    /// completion transition. Return [`Outcome::Transition`] to take the
    /// transition. The engine runs it with `state` as the source before the
    /// call to `init` or `handle` returns. Return [`Outcome::Unhandled`] if the
    /// guard of the transition is false.
    ///
    /// A completion event has no trigger, so [`Outcome::Handled`],
    /// [`Outcome::Defer`] and [`Outcome::LocalTransition`] are logic errors. A
    /// debug build asserts this. A release build takes each of them as
    /// [`Outcome::Unhandled`].
    ///
    /// The engine does not call this function for a final state. The default
    /// completion function answers [`Outcome::Unhandled`].
    async fn state_completion(
        &mut self,
        _state: &mut Self::State,
        _context: &mut Self::Context<'_, '_>,
    ) -> Result<Outcome<Self>, Self::Error> {
        Ok(Outcome::Unhandled)
    }

    /// Answers the completion event of the composite state `composite`.
    ///
    /// The engine calls this function once, right after the region of
    /// `composite` reached a final state and that final state became the
    /// active leaf. The engine runs a returned transition with `composite` as
    /// the source. Its other rules are the rules of
    /// [`Behavior::state_completion`].
    ///
    /// The default completion function answers [`Outcome::Unhandled`]. In this
    /// case `composite` stays active in its final state.
    async fn composite_completion(
        &mut self,
        _composite: Self::CompositeState,
        _context: &mut Self::Context<'_, '_>,
    ) -> Result<Outcome<Self>, Self::Error> {
        Ok(Outcome::Unhandled)
    }

    /// Runs `effect`, the effect that a transition carries.
    ///
    /// The engine calls this function at the point where UML runs the effect
    /// of the transition. The effect of a transition runs after the exit
    /// behaviors of the states that the transition leaves, and before the
    /// entry behaviors of the states that it enters. The engine does not call
    /// this function for a transition without an effect.
    async fn effect(
        &mut self,
        effect: Self::Effect,
        context: &mut Self::Context<'_, '_>,
    ) -> Result<(), Self::Error>;

    // sotu[impl vp.branch-selection]
    // uml[impl sm.pseudo.choice-without-true-guard]
    // uml[impl sm.trans.no-true-guard-at-choice]
    /// Returns the target that a transition continues with at `choice`.
    ///
    /// The engine calls this function when a transition reaches `choice`. This
    /// is after the exit behaviors and the effect of the segment that led to
    /// the choice, so the function sees each change that these behaviors made
    /// to the data of the machine. The function selects the branch of the
    /// choice. If more than one branch applies, it returns the first one in
    /// source order.
    ///
    /// The target, with its effect, is the next segment of the transition. The
    /// choice is the source of this segment. The target can be inside the
    /// composite state that contains the choice, this composite state itself, a
    /// state outside it, another choice, an exit point or the terminate
    /// pseudostate. A choice always returns a target, so a choice that has no
    /// branch cannot occur.
    ///
    /// The function does not receive the event, because the transition can
    /// also be an initial transition or a completion transition. A machine
    /// without a choice has the type [`Never`](crate::Never) as its
    /// [`Machine::Choice`], and its implementation is a `match` on a value of
    /// this type.
    async fn choice(
        &mut self,
        choice: Self::Choice,
        context: &mut Self::Context<'_, '_>,
    ) -> Result<Target<Self>, Self::Error>;

    /// Names the target that the machine enters after a behavior failed.
    ///
    /// The engine calls this function if an exit behavior, the effect function,
    /// a choice function or an entry behavior returned `error` during a
    /// transition, also during the initial transition. It does not call this
    /// function if a handler or a completion function failed, because the
    /// configuration of the machine is valid in these cases.
    ///
    /// If the function returns a target, the engine drops what is left of the
    /// configuration and runs no exit behavior. It then runs a transition from
    /// the top region to the target: the effect of the target, the entry
    /// behaviors from the outermost composite state inwards, and the completion
    /// events. The machine is then active, and the caller still receives
    /// `error`. A function of the machine that fails during this transition
    /// poisons the machine. A completion function that fails during this
    /// transition does not poison it. A target of [`Target::terminate`] or
    /// [`Target::exit`] ends the machine.
    ///
    /// If the function returns `None`, the machine is poisoned. This is the
    /// default.
    ///
    /// The function cannot fail. The engine does not recover from a failure
    /// that occurs during the recovery.
    async fn recovery(
        &mut self,
        _error: &Self::Error,
        _context: &mut Self::Context<'_, '_>,
    ) -> Option<Target<Self>> {
        None
    }
}
