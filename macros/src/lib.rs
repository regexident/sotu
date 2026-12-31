//! Procedural macros for `sotu`.
//!
//! This crate generates state machines from annotated `impl` blocks. Depend on
//! the `sotu` crate and keep its `macros` feature enabled. Do not depend on this
//! crate directly, because its version must match the version of `sotu`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use proc_macro::TokenStream;

mod analyze;
mod event;
mod generate;
mod machine;
mod parse;

/// Generates a state machine from an inherent `impl` block.
///
/// The attribute applies to an `impl` block without a trait. The functions of
/// the block that carry [`state`] or [`composite_state`] are the states of the
/// machine. The attribute keeps the block as it is, with the attributes of this
/// crate removed.
///
/// The attribute accepts these keys. Only `initial` is required.
///
/// - `initial = expression`: an expression that converts into a `Target` of the
///   machine, such as `State::Idle`.
/// - `event = Type` or `event = name: Type`: the type of the events. Without the
///   key, the type is the one in the first handler parameter `event: &Type`.
///   The form with a name gives the name of this parameter.
/// - `context = Type` or `context = name: Type`: the type of the context that
///   the caller gives to each call. The type can use the lifetimes `'ctx` and
///   `'data`. The default is `()` with the name `context`.
/// - `effect = Type`: the type of the effects that a transition can carry. One
///   function of the block carries [`effect`] and receives each effect.
/// - `error = Type`: the error type of the machine. The default is `Never`,
///   and a machine of this kind has no failure.
/// - `recovery = function`: the function that names the target to enter after
///   a function failed during a transition. The key needs `error`.
/// - `entry_point = Type`: the type of the entry points of the machine. A
///   parent enters the machine through a value of this type. One function of the
///   block carries [`entry_point`] and maps each value to the target that the
///   entry continues with. The default is `Never`, and the machine has no entry
///   point.
/// - `exit_point = Type`: the type of the exit points of the machine. A
///   function returns `Target::exit(value)` to end the machine with a value of
///   this type. The default is `Never`, and the machine has no exit point.
/// - `visibility = visibility`: the visibility of the generated types. The
///   default is `pub`.
/// - `derive(Trait, ...)`: the traits that the type `State` derives.
///
/// The attribute generates these items next to the block:
///
/// - the enum `State`, with one variant for each state that is not composite,
///   final states included
/// - the enum `CompositeState`, with one variant for each composite state, if
///   the block has one
/// - the enum `Choice`, with one variant for each choice, if the block has one
/// - the struct `History`, which is hidden from the documentation, if a
///   composite state declares history. It implements `Debug` if the key
///   `derive` lists `Debug`.
/// - the enum `SubmachineEntry`, which is hidden from the documentation, with
///   one variant for each submachine state, and the associated function of
///   `State` that returns the target of each of these states
/// - one hidden type for each submachine state, which connects the state to
///   its child machine
/// - `From<State>`, `From<CompositeState>` and `From<Choice>` for `Target`, so
///   that `State::Idle.into()` is a target
/// - the impls of `Machine`, `StateNode`, `CompositeNode` and `Behavior`, and
///   the impl of `HistoryStore` for `History`
/// - the function `state_machine`, which makes an `Uninitialized` machine in a
///   `const` context
///
/// The name of a variant is the name of its function in `PascalCase`.
///
/// # Blocking and awaitable machines
///
/// The functions that the machine uses decide how it runs. These are the
/// functions of the states, the functions that the keys `entry`, `exit` and
/// `completion` name, the functions with [`choice`], the function with
/// [`effect`], and the function that the key `recovery` names. If none of them
/// is an `async fn`, the impl is `blocking::Behavior`, and `state_machine`
/// returns a `blocking::Uninitialized`. If at least one of them is an
/// `async fn`, the impl is `awaitable::Behavior`, and `state_machine` returns
/// an `awaitable::Uninitialized`.
///
/// In an awaitable machine, each of these functions can be a plain `fn` or an
/// `async fn`. The generated code awaits a call of an `async fn` only. An
/// `async fn` that no key names and that has no attribute is an ordinary
/// function. It does not make the machine awaitable.
///
/// The engine never calls the function of a final state. An `async fn` with
/// [`final_state`] therefore does not make the machine awaitable either.
///
/// A function of an awaitable machine that takes the context and names its
/// lifetimes declares them itself, as in
/// `async fn enter<'ctx, 'data: 'ctx>(context: &mut Sink<'ctx, 'data>)`. The
/// anonymous form `Sink<'_, '_>` is also valid.
///
/// A composite state is a function with [`composite_state`]. It contains the
/// states and the composite states that name it with the key `parent`, and the
/// key `initial` gives the target that the machine enters when it enters the
/// composite state. The function of a composite state is a handler. The
/// machine offers an event to it when no state inside it answers the event.
/// A composite state carries no data.
///
/// A function with [`submachine_state`] is a state that runs a child machine.
/// The child is a machine of its own, which the parent owns in a field. The
/// variant of the state in `State` is a unit variant. The field holds the
/// configuration of the child. A submachine state carries no data.
///
/// A function with [`choice`] is a choice. The machine calls it when a
/// transition reaches the choice, and the function returns the `Target<Self>`
/// that the transition continues with. A target names a choice with
/// `Choice::Name.into()`.
///
/// A state function is a handler. It takes an optional receiver, `&self` or
/// `&mut self`, the optional event parameter `event: &Type` and the optional
/// context parameter `context: &mut Type`. The receiver comes first, and the
/// other parameters follow in any order. The handler returns an `Outcome<Self>`.
///
/// The functions that [`state`] names with `entry`, `exit` and `completion`
/// need no attribute. They take the same parameters as a handler, but not the
/// event. A function of the block that no key names and that has no attribute
/// stays an ordinary function.
///
/// Each further parameter of the form `name: &Type` or `name: &mut Type` of a
/// function of a state is data of this state. The variant of the state is then
/// a struct variant with the field `name: Type`, and every function of the
/// state that names `name` receives the field. A target that names the state
/// gives the data, as in `State::Counting { count: 0 }`. All uses of a name in
/// one state have the same type. The type `State` declares the generic
/// parameters of the block that its fields mention.
///
/// With the key `error`, each function except the recovery function can return
/// `Result<T, E>` in place of `T`. `E` is the error type of the machine or a
/// type that converts into it with `From`. The attribute finds such a function
/// by the written return type: the last segment of its path is `Result`. A type
/// alias with another name is not found. The recovery function returns
/// `Target<Self>` and takes the error as its one further parameter. The effect
/// function takes the effect as its one further parameter.
///
/// The attribute reports each problem that it finds in the block or in the
/// attributes, and keeps the block, so that the compiler also reports the
/// errors in the code of the user.
///
/// The generated code names the library through the crate `sotu`, so the crate
/// that uses the attribute must depend on `sotu` under that name.
#[proc_macro_attribute]
pub fn state_machine(attribute: TokenStream, item: TokenStream) -> TokenStream {
    machine::expand(attribute.into(), item.into()).into()
}

/// Marks a function of an `impl` block as a state of the machine.
///
/// The attribute accepts these keys. Each value is the name of a function of
/// the same block.
///
/// - `parent = function`: the composite state that contains the state. The
///   function carries [`composite_state`]. Without the key, the state is in the
///   top region.
/// - `entry = function`: the entry behavior of the state.
/// - `exit = function`: the exit behavior of the state.
/// - `completion = function`: the completion function of the state. It answers
///   with `Transition` or `Unhandled` right after the entry behavior.
///
/// The attribute has meaning only in an `impl` block that has
/// [`state_machine`]. That attribute reads and removes it. If the block has no
/// `state_machine`, the compiler reports an error at this attribute.
#[proc_macro_attribute]
pub fn state(_attribute: TokenStream, item: TokenStream) -> TokenStream {
    machine::expand_marker("state", item.into()).into()
}

/// Marks a function of an `impl` block as a composite state of the machine.
///
/// A composite state has one region, which holds the states and the composite
/// states that name it with their key `parent`. The function is the handler of
/// the composite state. It takes the same parameters as the handler of a
/// simple state, but no data, because a composite state carries none.
///
/// The attribute accepts these keys. Only `initial` is required.
///
/// - `initial = expression`: an expression that converts into a `Target` of the
///   machine. The machine enters this target when it enters the composite
///   state. The target has to be a state or a composite state that the
///   composite state contains. The expression cannot name `Self`, because it
///   is part of an impl of `CompositeState`. Write the effect of the initial
///   transition with `Target::from(State::Name).with(effect)`.
/// - `parent = function`: the composite state that contains this composite
///   state. Without the key, the state is in the top region.
/// - `entry = function`, `exit = function` and `completion = function`: the
///   entry behavior, the exit behavior and the completion function. They are
///   the same as the keys of [`state`].
/// - `history = shallow`, `history = deep`, `history = shallow(target)` or
///   `history = deep(target)`: the kind of history that the composite state
///   records, with an optional default history target. A composite state has
///   one history kind at most. The `target` is an expression like the one of
///   `initial`, with the same rules. It has to be a state or a composite state
///   that the composite state contains.
///
/// A composite state with history keeps a copy of a leaf, with the data of the
/// leaf. The machine makes the copy directly after the exit behavior of the
/// leaf, in these cases: the step exits the composite state, the entry that
/// follows the target of the step can end at an exit point or reach a choice
/// while the composite state contains the leaf, or the step goes to the
/// history of the composite state and the composite state stays active. If the
/// exit behavior of the leaf fails, the machine makes no copy. A transition to
/// `Target::history(CompositeState::Name)` enters the composite state and then
/// restores the copy. The history keeps the copy until the machine makes a new
/// one, or until the run ends. If the restoration enters the leaf, it enters a
/// second copy of it, so a change of the active data does not change the
/// history.
///
/// The history therefore gives the leaf of the last copy. In most cases, this
/// is the leaf of the last exit of the composite state. It is not always the
/// state that was active most recently. A failure that abandons the composite
/// state runs no exit behavior, and this makes no copy.
///
/// Shallow history restores the direct substate that contains the leaf. If this
/// substate is a composite state, the machine enters it by default. Deep
/// history restores the leaf and enters each composite state on the way to it
/// without its initial transition. If the leaf is a submachine state, deep
/// history also restores the child of the state at the record of the child, as
/// [`submachine_state`] says. Shallow history enters the child by default.
///
/// The machine enters the default history target of the composite state in
/// two cases. The first case is that no step made a copy. The second case is
/// that the copy is a final state directly in the composite state. If the
/// composite state has no default history target, the machine runs its initial
/// transition.
///
/// If the copy is a final state in a composite state below, the machine enters
/// a composite state by default and uses no default history target. For deep
/// history this is the composite state that holds the final state. For shallow
/// history this is the direct substate that contains the final state.
///
/// A machine with history derives `Clone` for `State`, because the history
/// keeps a copy of the leaf. The key `derive` does not need to list `Clone`.
/// The data of each state then has to implement `Clone`. If one type does not,
/// the compiler reports the type at its data parameter. A machine without
/// history needs no `Clone`.
///
/// The macro cannot check the expression of `initial`, because it can have any
/// type that converts into a `Target`. These three mistakes compile, and each
/// one is a logic error:
///
/// - The `initial` of a composite state names the composite state itself.
/// - Two composite states name each other through `initial`.
/// - The `initial` of a composite state names a state that the composite state
///   does not contain.
///
/// In the first two cases, `init` and `handle` loop without end in a release
/// build. In the third case, a debug build asserts, and a release build gives
/// an empty entry path. The same holds for the default history target.
///
/// The attribute has meaning only in an `impl` block that has
/// [`state_machine`]. That attribute reads and removes it. If the block has no
/// `state_machine`, the compiler reports an error at this attribute.
#[proc_macro_attribute]
pub fn composite_state(_attribute: TokenStream, item: TokenStream) -> TokenStream {
    machine::expand_marker("composite_state", item.into()).into()
}

/// Marks a function of an `impl` block as a submachine state of the machine.
///
/// A submachine state runs a child machine in place of a state. The function is
/// the handler of the state. It takes the same parameters as the handler of a
/// simple state, but no data. The machine offers an event to the child first.
/// If the child does not handle the event, the machine offers it to the handler
/// of the submachine state, and then to the composite states that contain it.
///
/// The attribute accepts these keys. The keys `machine` and `field` are
/// required.
///
/// - `machine = Type`: the type of the child machine. The child is a machine of
///   the same mode as the parent. An awaitable parent can also use a blocking
///   child. A blocking parent with an awaitable child is a compile-time error
///   at this value. A child that has exit points needs the key `exit_point`,
///   or the compiler reports an error at this value. The error type of the
///   child converts into the error type of the parent with `From`. Without the
///   key `events`, the event type of the parent carries each event type of the
///   child. The `Event` derive of the child does this for a parent enum that has
///   a variant, and a `Carries` impl, for each of these types. The compiler
///   reports a parent that does not meet one of these rules at this value.
/// - `field = name`: the field of the machine that holds the child. It has the
///   type `Submachine<Type>`, where `Type` is the value of `machine`. Each
///   submachine state names its own field, also if two states have the same
///   child type, so that each state keeps its own data and history.
/// - `parent = function`: the composite state that contains the state. Without
///   the key, the state is in the top region. A submachine state cannot be a
///   parent, because it has no region of the parent.
/// - `entry = function` and `exit = function`: the entry behavior and the exit
///   behavior of the state. The entry behavior runs before the child starts,
///   and the exit behavior runs after the child ended.
/// - `completion = function`: the completion function of the state. The machine
///   calls it when the child reaches a final state in its top region.
/// - `events = Type`: the event map of the state, a type that implements
///   `EventMap<ParentEvent, ChildEvent>`. Use it if the events of the child do
///   not have the form that the events of the parent carry. The child receives
///   only the events that the map projects. The handler of the submachine state
///   receives each other event. Without the key, the map is `Probe`, which uses
///   the `SubEvent` implementation of the child. The compiler reports a type of
///   another shape at this value.
/// - `context = function`: the function that gives the child its context. It
///   borrows the context of the child from the context of the parent. It takes
///   the context of the parent as `&mut` and returns the context of the child
///   as `&mut`. It has no receiver and no event, it cannot fail and it is not
///   an `async fn`. It does not change the mode of the machine. Without the
///   key, the child receives the context of the parent, so that the two context
///   types are the same type. The compiler reports a function of another shape
///   at this value. A context type with lifetimes needs a function that names
///   them:
///
///   ```text
///   fn motor_context<'a, 'ctx, 'data: 'ctx>(
///       context: &'a mut Parts<'ctx, 'data>,
///   ) -> &'a mut motor::Context<'ctx, 'data> {
///       &mut context.motor
///   }
///   ```
///
/// - `exit_point = function`: the continuation of the state. The machine calls
///   it when a transition of the child goes to an exit point of the child,
///   also if the recovery of the child ends there. The parent then does not
///   recover, and the caller still receives the error of the child. If a
///   behavior of the continuation fails, the parent recovers, and the caller
///   receives this later error. The function has the form
///   `fn(ExitPoint) -> Target<Self>`. It takes the exit point of the child by
///   value and returns the target of the parent that continues the
///   transition, as the entry point function of a machine does for an entry
///   point. It reads no state and cannot fail, so it has no
///   receiver, no context and no event, it does not return a `Result` or an
///   `Outcome`, and it is not an `async fn`. The compiler reports each other
///   shape at the function. A parent that must decide at run time returns a
///   target that is a choice. The parent runs the choice after the child and
///   the submachine state exited. If the function returns
///   `Target::terminate()`, the child and the submachine state exit, the
///   effect of the target runs, and the root machine ends. No other state
///   exits.
///
/// The type `State` has a unit variant with the name of the function in
/// `PascalCase`, as in `State::Loading`. A target that names the variant enters
/// the child at its default entry. The child runs its own initial transition,
/// with its own history. The field holds the configuration of the child, which
/// the method `state` of the field returns, as in `machine.child.state()`. The
/// associated function of `State` with the name of the function gives the same
/// target as the variant, as in `State::loading()`. The associated function
/// with the suffix `_via` takes an entry point of the child and gives the
/// target that enters the child through it, as in
/// `State::loading_via(child::Entry::Ajar)`. The machine runs the
/// entry behavior of the submachine state first. Then it runs the entry point
/// function of the child and the transition that the function returns.
///
/// When the machine exits the submachine state, or when a transition of the
/// child goes to an exit point, the field keeps the leaf of the child, with its
/// data, as a record. A deep history that restores the state enters the child
/// at this leaf. Each other entry of the state and the end of the run drop the
/// record. The record is lost if the entry behavior of the submachine state
/// fails, also when a deep history restores the state. It is also lost if a
/// behavior of the child fails during the restore, or if the parent later
/// abandons the restored child without an exit.
///
/// The field holds the history of the child. It lasts until the run of the root
/// machine ends. The macro generates `Machine::reset_submachines`, which resets
/// each field of a submachine state. It also generates
/// `Machine::discard_submachine`, which the engine calls where the parent drops
/// a submachine state without the exit behaviors. The call drops the
/// configuration of the child and runs no behavior.
///
/// A machine can fail while it runs a child. The error of the child converts
/// into the error of the parent. The machine that selected the failing
/// transition recovers. If it has no recovery function, or its recovery fails,
/// the failure is a failure of the transition of its parent.
///
/// The attribute has meaning only in an `impl` block that has
/// [`state_machine`]. That attribute reads and removes it. If the block has no
/// `state_machine`, the compiler reports an error at this attribute.
#[proc_macro_attribute]
pub fn submachine_state(_attribute: TokenStream, item: TokenStream) -> TokenStream {
    machine::expand_marker("submachine_state", item.into()).into()
}

/// Marks a function of an `impl` block as a final state of the machine.
///
/// A final state has no behavior and no outgoing transition. The function has
/// no parameter, no return type and an empty body, as in `fn done() {}`. It
/// only gives the state its name. The machine never calls it.
///
/// The attribute accepts one key.
///
/// - `parent = function`: the composite state that contains the final state.
///   The function carries [`composite_state`]. Without the key, the final state
///   is in the top region.
///
/// A final state is a unit variant of the type `State`. When a transition makes
/// a final state the active state in the region of a composite state, the
/// machine takes the completion transition of this composite state in the same
/// call. When a transition makes a final state the active state in the top
/// region, the machine ends with `Termination::Completed` and runs no exit
/// behavior. A final state offers each event to the state that contains it.
///
/// The attribute has meaning only in an `impl` block that has
/// [`state_machine`]. That attribute reads and removes it. If the block has no
/// `state_machine`, the compiler reports an error at this attribute.
#[proc_macro_attribute]
pub fn final_state(_attribute: TokenStream, item: TokenStream) -> TokenStream {
    machine::expand_marker("final_state", item.into()).into()
}

/// Marks a function of an `impl` block as a choice of the machine.
///
/// A choice is a pseudostate that selects the next target of a transition when
/// the transition reaches it. The machine first runs the exit behaviors and the
/// effect of the transition up to the choice, and then it calls the function.
/// The function sees the changes that these behaviors made to the machine and
/// to the context. It returns the `Target<Self>` that the transition continues
/// with. The target can carry an effect, and it can name another choice.
///
/// The function takes an optional receiver, `&self` or `&mut self`, and the
/// optional context parameter `context: &mut Type`, in any order. It takes no
/// event, because the transition that reaches the choice can also be an initial
/// transition or a completion transition. It takes no data, because a choice
/// carries none. In a machine with the key `error`, the function can return
/// `Result<Target<Self>, E>`. In an awaitable machine, the function can be an
/// `async fn`.
///
/// The function selects exactly one target. If more than one branch applies,
/// the function returns the first one in source order.
///
/// The attribute accepts one key.
///
/// - `parent = function`: the composite state that contains the choice. The
///   function carries [`composite_state`]. Without the key, the choice is in the
///   top region.
///
/// A choice is a unit variant of the type `Choice`, which has the name of the
/// function in `PascalCase`.
///
/// The attribute has meaning only in an `impl` block that has
/// [`state_machine`]. That attribute reads and removes it. If the block has no
/// `state_machine`, the compiler reports an error at this attribute.
#[proc_macro_attribute]
pub fn choice(_attribute: TokenStream, item: TokenStream) -> TokenStream {
    machine::expand_marker("choice", item.into()).into()
}

/// Marks a function of an `impl` block as the effect function of the machine.
///
/// The machine declares the effect type with the key `effect` of
/// [`state_machine`], and exactly one function of the block carries this
/// attribute. The attribute has meaning only in an `impl` block that has
/// [`state_machine`]. That attribute reads and removes it. If the block has no
/// `state_machine`, the compiler reports an error at this attribute.
#[proc_macro_attribute]
pub fn effect(_attribute: TokenStream, item: TokenStream) -> TokenStream {
    machine::expand_marker("effect", item.into()).into()
}

/// Marks a function of an `impl` block as the entry point function of the
/// machine.
///
/// The machine declares the type of its entry points with the key `entry_point`
/// of [`state_machine`], and exactly one function of the block carries this
/// attribute. A parent that has the machine as a submachine state enters it
/// through one of its entry points, as in `State::name_via(entry_point)`. The
/// function maps the entry point to the `Target<Self>` that the entry continues
/// with. The target can carry an effect.
///
/// The function takes the entry point by value as its one parameter. It has no
/// receiver and no context, because the machine has not started when its
/// parent enters it. It is a plain `fn`, it returns no `Result`, and it cannot
/// see the event.
///
/// The attribute has meaning only in an `impl` block that has
/// [`state_machine`]. That attribute reads and removes it. If the block has no
/// `state_machine`, the compiler reports an error at this attribute.
#[proc_macro_attribute]
pub fn entry_point(_attribute: TokenStream, item: TokenStream) -> TokenStream {
    machine::expand_marker("entry_point", item.into()).into()
}

/// Derives `From`, `Carries` and `SubEvent` for an event enum.
///
/// The derive applies to an enum in which each variant has exactly one unnamed
/// field, and no two variants have the same field type. For each field type
/// `T`, the derive writes `From<T>` for the enum and `Carries<T>` for the
/// enum. It also writes `SubEvent<P>` for the enum, for every type `P` that
/// implements `Carries<T>` for each of these field types `T`. The enum can
/// have generic parameters, and it can have no variant.
///
/// The derive reports each of these problems at the item that causes it:
///
/// - The item is not an enum.
/// - A variant does not have exactly one unnamed field.
/// - A variant has the same field type as an earlier variant.
///
/// The generated code names the trait `Carries` through the crate `sotu`, so
/// the crate that uses the derive must depend on `sotu` under that name.
#[proc_macro_derive(Event)]
pub fn derive_event(input: TokenStream) -> TokenStream {
    event::expand(input.into()).into()
}
