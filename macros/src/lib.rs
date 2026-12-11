//! Procedural macros for the `sotu` crate.
//!
//! The macros are re-exported by `sotu` behind its default `macros` feature,
//! so most users never name this crate directly.
//!
//! [`state_machine`] turns an impl block of handlers into a complete state
//! machine, and the item attributes [`state`], [`final_state`], [`superstate`],
//! [`submachine`], [`action`], [`completion`], [`exit_point_handler`],
//! [`effect_handler`], [`entry_point_handler`] and [`initial`] mark the
//! functions it consumes.
//! [`derive@Event`] builds the event enum that a machine and its parents share.

mod analyze;
mod codegen;
mod event_derive;
mod lower;
mod parse;

/// Derive the `From`, `Variant` and `SubEvent` implementations of an event enum.
///
/// Every variant of the enum must be a tuple variant holding exactly one
/// value, and no two variants may hold the same type. For each variant
/// `V(T)` the derive implements [`From<T>`] and `sotu::event::Variant<T>`
/// for the enum. It also implements `sotu::event::SubEvent<P>` for every
/// parent event `P` that implements `Variant<T>` for all of the enum's variant
/// types, which makes the enum a child event of any such parent. An enum
/// without variants is a child event of every parent and accepts none of
/// their events.
///
/// # Examples
///
/// ```ignore
/// use sotu::Event;
///
/// struct Tick;
/// struct Reset;
///
/// #[derive(Event)]
/// enum Command {
///     Tick(Tick),
///     Reset(Reset),
/// }
/// ```
///
/// Doc tests of a procedural macro crate cannot depend on `sotu`, which
/// depends on this crate, so the example above is not compiled here. The
/// expansion is covered by the tests of the `sotu::Event` re-export.
#[proc_macro_derive(Event)]
pub fn derive_event(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);

    event_derive::expand(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Generate a state machine from an impl block of state handlers.
///
/// Functions marked with `#[state]` become the leaf states of the machine,
/// functions marked with `#[superstate]` its superstates, and functions marked
/// with `#[submachine]` the mounts of other machines. The macro implements
/// `sotu::blocking::IntoStateMachine` for the storage type, and
/// `sotu::blocking::State` and `sotu::blocking::Superstate` for the generated
/// enums, or their counterparts in `sotu::awaitable`. The extension trait
/// `IntoStateMachineExt`, which `sotu::prelude` brings into scope, then turns
/// the storage into a running machine.
///
/// Key values are written as tokens, and a value written as a string literal is
/// rejected. Each key may appear once. Invalid keys are reported on their own
/// as a compile error, without the impl block being examined. Once the keys
/// parse, the errors found in the impl block are combined into one compile
/// error, along with a missing `initial`. A function whose item attribute has
/// invalid arguments is not classified, so its inputs are not checked.
///
/// # Keys
///
/// | Key | Value | Default | Effect |
/// |-----|-------|---------|--------|
/// | `initial` | function name or expression | none, required | The initial transition of the machine. The name of an `#[initial]` function takes the target and the effect from that function. Any other expression builds the target of a transition without effect, such as `State::idle()` or `Superstate::powered()`, and any value that implements `Into<StateTarget<Self>>` is accepted. Only the leaf of the target and the superstates above it are entered, and a target built with `Superstate::name_via(entry_point)` also runs that entry point's effect. |
/// | `context` | type | `()` | The context handed to every handler, action and hook, which becomes `type Context<'ctx, 'data: 'ctx> = Type`. The type may use `'ctx`, `'data` and any lifetime of the impl block. |
/// | `exit_point` | type | `::core::convert::Infallible` | The exit points through which the machine can be left, which becomes `type ExitPoint = Type`. A handler leaves through one with `Target::ExitPoint`. |
/// | `effect` | type | `()` | The effects of the machine's transitions, which becomes `type Effect = Type`. The machine then declares exactly one `#[effect_handler]`. |
/// | `event_identifier` | identifier | `event` | The name of the event input of handlers. |
/// | `context_identifier` | identifier | `context` | The name of the context input of handlers, actions, exit point handlers and the effect handler. |
/// | `submachine_identifier` | identifier | `submachine` | The name of the input that borrows a mounted machine's storage. |
/// | `exit_point_identifier` | identifier | `exit_point` | The name of the input of an exit point handler that receives the mounted machine's exit value. |
/// | `effect_identifier` | identifier | `effect` | The name of the input of the effect handler that receives an effect. |
/// | `entry_point` | type | `::core::convert::Infallible` | The entry points at which a parent can enter the machine. The machine then declares exactly one `#[entry_point_handler]`. |
/// | `entry_point_identifier` | identifier | `entry_point` | The name of the input of the entry point handler that receives an entry point. |
/// | `before_dispatch` | path | no hook | A function called just before each node handles an event. |
/// | `after_dispatch` | path | no hook | A function called just after each node handled an event. |
/// | `before_transition` | path | no hook | A function called just before the first exit action of a transition. |
/// | `after_transition` | path | no hook | A function called just after the last entry action of a transition. |
/// | `before_completion` | path | no hook | A function called just before each completing node's completion function. |
/// | `after_completion` | path | no hook | A function called just after each completing node's completion function. |
/// | `visibility` | visibility | `pub` | The visibility of the generated enums and their constructors, such as `pub(crate)`. |
/// | `state(...)` | list | see below | The options of the generated `State` enum. |
/// | `superstate(...)` | list | see below | The options of the generated `Superstate` enum. |
/// | `awaitable` | bare flag | absent | Makes the machine awaitable even if no function is an `async fn`. |
///
/// A dispatch hook takes `&mut self`, the node as a
/// `StateOrSuperstate<'_, State, Superstate>` and the event by reference. A
/// completion hook takes `&mut self` and the completing node as a
/// `StateOrSuperstate<'_, State, Superstate>`, and fires for a completing node
/// even if it has no completion function. A transition hook takes `&mut self`,
/// the source state and the target state by reference. Each may take the
/// context as a trailing parameter, and the generated code passes the context
/// only to hooks that take it. In the node of a dispatch or completion hook,
/// `Superstate` is `()` for a machine with neither superstates nor mounts and
/// carries a lifetime if its variants borrow local storage or hold a mount. A
/// hook that is absent keeps the no-op default of the `IntoStateMachine` trait.
/// Hooks may be methods of the impl block, named as `Self::name`, or free
/// functions.
///
/// Identifier keys classify inputs by name only, so a renamed identifier
/// replaces the default name, which then declares local storage like any other
/// reference input.
///
/// The options of `state(...)` and `superstate(...)` are:
///
/// | Option | Applies to | Default | Effect |
/// |--------|------------|---------|--------|
/// | `name = Name` | both | `State` and `Superstate` | The name of the generated enum. |
/// | `derive(Trait, ...)` | both | no derives | Traits to derive on the generated enum. |
/// | `custom` | `state` only | absent | The impl block uses an enum that the user defines, so the macro generates no enum and no constructors. The enum needs one struct variant per state handler, named after the handler in PascalCase or by its `name` key, with fields named and typed like the handler's local storage, and one tuple variant per mount that holds the child's `State`. Cannot be combined with `derive`. |
///
/// # Awaitable machines
///
/// The machine is awaitable when any `#[state]`, `#[superstate]` or
/// `#[submachine]` handler, `#[action]`, `#[completion]` function,
/// `#[exit_point_handler]` or `#[effect_handler]` is an `async fn`, when a
/// hook names an `async fn` of the impl block as `name` or `Self::name`, or
/// when `awaitable` is given. An awaitable machine implements the traits of
/// `sotu::awaitable` in place of those of `sotu::blocking`, awaits its `async`
/// handlers, actions, completion functions and hooks, and calls its plain ones
/// directly. Hooks defined elsewhere are not
/// inspected, so a machine whose only `async` items are such hooks must declare
/// `awaitable`. An awaitable machine can mount submachines of either mode, and
/// a blocking machine can mount blocking submachines only.
///
/// # Handlers and their inputs
///
/// The event type of the machine is the type behind the event reference, as in
/// `event: &Event`. It is `()` when no handler takes an event, which makes the
/// machine usable through `step`. The context input has the type
/// `&mut Ctx<'_, '_>`, where `Ctx` is the type given to `context`.
///
/// Every handler, action, exit point handler and effect handler may take the
/// context input. Two lifetimes exist because `&'a mut T` is invariant in `T`:
/// with only one, a context such as `Writer<'a>` holding `&'a mut Vec<&'a str>`
/// could not be rebuilt for each event inside a loop.
///
/// A handler may declare generics only through the impl block. Inputs are
/// plain identifiers. The event input must be a shared reference, and every
/// input other than the receiver, the event, the context, the exit value of an
/// exit point handler and the entry point of an entry point handler must be a
/// reference. A handler's attributes other than the ones of `sotu` stay on the
/// function, and its doc comments are copied to its variant.
///
/// A handler returns `sotu::Outcome<Self>`. `Transition(target, ())` and
/// `LocalTransition(target, ())` take a `sotu::Target` and the effect of the
/// transition, which is `()` unless the machine declares `effect = Type`. A
/// leaf state or the `StateTarget` of a generated `Superstate::name()`
/// constructor converts into the target with `.into()`. `Transition` is the
/// external kind and `LocalTransition` the local kind of UML state machines, as
/// described in the documentation of `sotu::Outcome`.
///
/// # Item attributes
///
/// [`#[state]`](macro@state) declares a leaf state. Its inputs are an optional
/// receiver (`&self` or `&mut self`, the shared storage), an optional event, an
/// optional context, and any number of local storage references. A local
/// storage input becomes a field of the state's variant and a parameter of its
/// constructor. `#[default]` or `#[default = expression]` on such an input
/// removes it from the constructor and fills it with `Default::default()` or
/// the expression.
///
/// [`#[final_state]`](macro@final_state) declares a final state: a leaf
/// without behavior, written `fn name() {}` with no inputs, no return type and
/// an empty body. It becomes a variant without fields and a constructor like
/// any other leaf, and is a target like any other leaf. Its function is never
/// called and stays in the impl block with `dead_code` allowed. Every event
/// that reaches a final state is dispatched starting at its superstate, and no
/// dispatch hook runs for the final state itself. Entering a final state
/// completes its superstate, or the machine when the final state lies at the
/// top level, which then terminates with `Termination::Completed`.
///
/// [`#[superstate]`](macro@superstate) declares a node that groups states and
/// other superstates. Its inputs are the same as those of a state, except that
/// local storage inputs are borrowed from the active leaf, so the leaves below
/// it need fields of the same names and types. A superstate with local storage
/// cannot contain a mount, because the leaves below a mount belong to the
/// mounted machine and have no such fields.
///
/// [`#[submachine]`](macro@submachine) mounts another machine as a node. The
/// annotated function is the mount handler, which receives the events that
/// reach the mount node. Its inputs are an optional receiver, event and
/// context, and optionally the `submachine` input, a reference to the child's
/// storage. The `submachine` input and the receiver cannot be combined, because
/// the input borrows a field of the storage that the receiver borrows whole.
/// The same restriction applies to the actions and the exit point handler of a
/// mount that take the `submachine` input. The mount handler takes no local
/// storage.
///
/// [`#[action]`](macro@action) declares an entry or exit action. Its inputs are
/// an optional receiver, an optional context and references to the local
/// storage of the state or superstate that names it. The actions of a mount
/// may also take the `submachine` input.
///
/// [`#[completion]`](macro@completion) declares a completion function, which
/// `completion = name` on `#[state]` or `#[superstate]` names. A state
/// completes right after it is entered, and a superstate completes when one of
/// its final states is entered. The completion function of the completing node
/// then answers the completion with an outcome of the machine: `Handled` keeps
/// the configuration, and a transition is taken as a completion transition,
/// within the same call and before any later event. Its inputs are those of an
/// entry action of the node: an optional receiver, an optional context and
/// references to the local storage of the node. It takes no event and no
/// `submachine` input. Several nodes may name the same completion function.
///
/// [`#[exit_point_handler]`](macro@exit_point_handler) declares the function
/// that answers the exit value of a mounted machine with an outcome of the
/// parent. It takes the exit value by value, named by `exit_point_identifier`,
/// and may take the receiver, the context and the `submachine` input.
///
/// [`#[effect_handler]`](macro@effect_handler) declares the one function that
/// runs the effects of a machine with `effect = Type`. It takes the effect by
/// reference, named by `effect_identifier`, and may take the receiver and the
/// context.
///
/// [`#[entry_point_handler]`](macro@entry_point_handler) declares the one
/// function that turns an entry point of a machine with `entry_point = Type`
/// into the target and the effect of the transition from it, as
/// `(StateTarget<Self>, Effect)`. It takes only the entry point by value, named
/// by `entry_point_identifier`, and is not an `async fn`. The target may name
/// an entry point of one of the machine's own mounts, which is then entered the
/// same way one level deeper.
///
/// [`#[initial]`](macro@initial) declares a function that describes an initial
/// transition. Exactly one `initial` key names it. It takes no inputs and
/// returns the target of the transition together with its effect, as
/// `(StateTarget<Self>, Effect)`, where `Effect` is `()` unless the machine
/// declares `effect = Type`. `initial = start` on
/// `#[state_machine]` or `#[superstate]` names the function `start`. The machine
/// runs the effect of its own initial transition through its effect handler on
/// every initialization and restart, before the first entry action. The effect
/// of a superstate's initial transition runs right after the entry action of
/// the superstate, when the superstate is the node that the target of a
/// transition names or lies below that node, and the level below it is entered
/// too. Initializing a deserialized machine runs no initial effect.
///
/// A mount is entered by default when the node that the target of a transition
/// names is the mount node, as with its constructor `Superstate::name()`, or a
/// superstate enclosing it. Entering such a mount takes the initial transition
/// of the mounted machine, whose effect runs right after the mount's entry
/// action and before the first entry action of the mounted machine. Every
/// superstate of the mounted machine on the way to the entered state then runs
/// its initial effect too, even if the initial target of that machine names a
/// state below it. These effects run through the effect handler of the mounted
/// machine with its storage and context.
///
/// A transition into an entry point, whose target is
/// `Superstate::name_via(entry_point)`, names the mount node without entering
/// it by default. It exits as any transition to the mount node does, then
/// enters down to and including the mount, which creates the instance and runs
/// the mount's entry action. The effect of the entry point handler of the
/// mounted machine then runs through its effect handler with its storage and
/// context, in place of its initial transition, and the mounted machine is
/// entered down to the target of that handler. Composite nodes of the mounted
/// machine at or below the node that this target names are entered through
/// their initial transitions. A mounted machine without entry points has the
/// constructor too, but `Infallible` as its argument type, so it can not be
/// called.
///
/// The target of an initial transition may be such a constructor call as well.
/// Entering the node of a superstate through its initial transition, whether
/// that is an `#[initial]` function or an `initial` expression, then runs the
/// entry effect of the entry point it names in the same order as a transition
/// into that entry point: after the mount's entry action, in place of the
/// initial transition of the mounted machine. The same holds for the initial
/// target of a mounted machine, which a parent takes when it enters the mount
/// by default. The constructors of the superstate and of the mount themselves
/// still return targets that name their leaf, so that a transition to them
/// carries no entry effect of its own.
///
/// A transition whose target is `State::name(child_state)` enters the mounted
/// machine directly and runs no initial effect and no entry effect. This
/// extends UML and weakens the encapsulation of the mounted machine, and exists
/// so that history kept by the parent can restore its configuration. The
/// initial target of a superstate enclosing the mount may be
/// `State::name(child_state)` as well, but entering that superstate through its
/// initial transition enters the mount by default and runs the initial effects
/// of the mounted machine.
///
/// The target that a superstate's initial function returns must name a node
/// inside the superstate, not the superstate itself. The superstate's
/// constructor rejects a target whose leaf lies outside the superstate, and a
/// target that names an enclosing superstate: it panics in debug builds with
/// `initial transition to a target outside its composite`, and in release
/// builds returns a target that names the leaf, which enters it directly.
///
/// An initial function that calls the constructor of its own superstate,
/// directly or through other initial functions or `initial` expressions,
/// recurses without bound, because the constructor calls the function in turn.
///
/// `sotu` calls an initial function whenever it needs either half of its
/// result, so the function must have no side effects and must return the same
/// target and effect each time. Violating this is a logic error: the machine
/// stays memory-safe and does not panic, but the state entered and the effect
/// run may come from different calls.
///
/// The keys of the item attributes are:
///
/// | Attribute | Key | Default | Effect |
/// |-----------|-----|---------|--------|
/// | `#[state]`, `#[final_state]` | `name = Name` | PascalCase of the function name | The name of the variant. The constructor is its snake_case form. |
/// | `#[state]`, `#[superstate]`, `#[submachine]` | `superstate = handler` | top level | The `#[superstate]` or `#[submachine]` handler that encloses the node. |
/// | `#[final_state]` | `superstate = handler` | top level | The `#[superstate]` handler that encloses the final state, which completes when the final state is entered. A final state cannot lie directly inside a `#[submachine]` node. |
/// | `#[state]`, `#[superstate]`, `#[submachine]` | `entry_action = action` | none | The `#[action]` that runs when the node is entered. |
/// | `#[state]`, `#[superstate]`, `#[submachine]` | `exit_action = action` | none | The `#[action]` that runs when the node is left. |
/// | `#[state]`, `#[superstate]` | `completion = function` | none | The `#[completion]` function that runs when the node completes. Without it, a completing node handles its completion and keeps the configuration. |
/// | `#[state]`, `#[superstate]` | `local_storage(field: Type, ...)` | none | Extra fields of the variant that no handler input declares. A `#[superstate]` uses the listed type as written, so it must be the reference that the superstate borrows from the leaf, such as `unit: &'sub mut char` or `unit: &'sub char`. The leaf declares the plain `unit: char` field. |
/// | `#[superstate]` | `initial = function name or expression` | none | The initial transition of the superstate, named or written as for `#[state_machine]`. The generated constructor `Superstate::name()` enters the superstate at the leaf of its target. The target of an `#[initial]` function must lie inside the superstate, and may enter a mount with `Superstate::name_via(entry_point)`. |
/// | `#[superstate]`, `#[submachine]` | `name = Name` | PascalCase of the function name | The name of the variant. |
/// | `#[submachine]` | `machine = Type` | none, required | The type of the mounted machine. |
/// | `#[submachine]` | `field = ident` | none, required | The field of the storage that holds the mounted machine. |
/// | `#[submachine]` | `factory = path` | `Default::default()` | A function `fn(&mut self, &mut Context) -> Machine` that creates the machine. Only valid for an `Option<Machine>` field. |
/// | `#[submachine]` | `context = path` | the parent's context unchanged | A function from the parent's context to the child's, called for each call into the child. `sotu::event::unit_context` maps any context to `()`. |
/// | `#[submachine]` | `exit_point_handler = handler` | none | The `#[exit_point_handler]` that receives the child's exit values. Required when the child declares an exit point type. |
/// | `#[action]`, `#[completion]`, `#[exit_point_handler]`, `#[effect_handler]`, `#[entry_point_handler]`, `#[initial]` | none | | These attributes take no arguments. |
///
/// A mount's entry action runs after the child is created and its exit action
/// runs before the child is released. The type of the `field` decides how the
/// child lives. An `Option<Machine>` field is filled when the mount is entered,
/// unless it already holds a child, and emptied when the mount is left, so the
/// child is created and dropped with the mount. A plain `Machine` field is
/// never created or dropped by a transition and keeps its storage while the
/// mount is inactive.
///
/// # Generated items
///
/// - `State`, an enum with one struct variant per `#[state]` and per
///   `#[final_state]`, and one tuple variant per `#[submachine]`. Local storage inputs are the fields of a state
///   variant, and the variant of a mount holds the child's `State`.
/// - A constructor per state variant, named after the variant in snake_case,
///   taking the fields that have no `#[default]`. A mount's constructor takes
///   the child's state.
/// - `Superstate`, an enum with one variant per `#[superstate]` and per
///   `#[submachine]`. The variant of a mount holds a
///   `sotu::SubmachineNode`, which is `Mount` for the mount node and `Inner`
///   for a superstate of the child. The enum has a lifetime parameter if a
///   superstate borrows local storage or the machine has a mount, and the
///   superstate type is `()` if the machine has neither superstates nor mounts.
/// - For each `#[superstate]` with `initial` and for each mount, a constructor
///   `Superstate::name()` that returns a `StateTarget` naming the node itself,
///   so that a transition to it exits and re-enters the node. The target
///   enters a superstate at the leaf of its initial transition, and a mount at
///   the child's initial state.
/// - For each mount, a constructor `Superstate::name_via(entry_point)` that
///   returns a `StateTarget` entering the mounted machine at that entry point.
/// - `From<State>` for `StateTarget<Self>` and for `Target<Self>`, also for a
///   `custom` state enum. Both build a target that names the leaf itself.
/// - The trait implementations named above, and the implementations that let
///   the machine be mounted in another machine.
///
/// Machines without exit points have `Infallible` as their exit point type. A
/// handler that returns `Transition(Target::ExitPoint(value), ())` at the root
/// of a machine terminates it. A handler or an exit point handler that returns
/// `Transition(Target::Terminate, ())` from any depth terminates the root
/// machine without running exit actions. As an exception, an exit point handler
/// first runs those of the levels below its mount node.
///
/// # Examples
///
/// A machine with a superstate, local storage, actions and a hook:
///
/// ```ignore
/// use sotu::prelude::*;
///
/// #[derive(Default)]
/// struct Lamp {
///     log: Vec<&'static str>,
///     transitions: u32,
/// }
///
/// struct Toggle;
///
/// #[derive(Event)]
/// enum Event {
///     Toggle(Toggle),
/// }
///
/// #[state_machine(initial = State::off(), after_transition = Self::count)]
/// impl Lamp {
///     #[superstate(entry_action = enter_powered, exit_action = exit_powered)]
///     fn powered(event: &Event) -> Outcome<Self> {
///         match event {
///             Event::Toggle(_) => Super,
///         }
///     }
///
///     #[state(superstate = powered)]
///     fn off(event: &Event) -> Outcome<Self> {
///         match event {
///             Event::Toggle(_) => Transition(State::on(100).into(), ()),
///         }
///     }
///
///     #[state(superstate = powered)]
///     fn on(brightness: &mut u8, event: &Event) -> Outcome<Self> {
///         match event {
///             Event::Toggle(_) => Transition(State::off().into(), ()),
///         }
///     }
///
///     fn count(&mut self, _source: &State, _target: &State) {
///         self.transitions += 1;
///     }
///
///     #[action]
///     fn enter_powered(&mut self) {
///         self.log.push("enter powered");
///     }
///
///     #[action]
///     fn exit_powered(&mut self) {
///         self.log.push("exit powered");
///     }
/// }
/// ```
///
/// A machine that mounts another machine, with a factory and an exit point handler:
///
/// ```ignore
/// #[state_machine(initial = State::idle())]
/// impl Washer {
///     #[state]
///     fn idle(event: &Event) -> Outcome<Self> {
///         match event {
///             Event::Start(_) => Transition(Superstate::loading().into(), ()),
///             Event::Close(_) | Event::Tick(_) => Super,
///         }
///     }
///
///     #[submachine(
///         machine = door::Door,
///         field = door,
///         factory = Self::new_door,
///         exit_point_handler = door_exited
///     )]
///     fn loading(event: &Event) -> Outcome<Self> {
///         match event {
///             Event::Start(_) | Event::Close(_) | Event::Tick(_) => Super,
///         }
///     }
///
///     #[exit_point_handler]
///     fn door_exited(exit_point: door::DoorExit) -> Outcome<Self> {
///         match exit_point {
///             door::DoorExit::Closed => Transition(State::idle().into(), ()),
///         }
///     }
///
///     fn new_door(&mut self, _context: &mut ()) -> door::Door {
///         door::Door::default()
///     }
/// }
/// ```
///
/// Doc tests of a procedural macro crate cannot depend on `sotu`, which depends
/// on this crate, so the examples above are not compiled here.
#[proc_macro_attribute]
pub fn state_machine(
    arguments: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let arguments = syn::parse_macro_input!(arguments as parse::MachineArgs);
    let item = syn::parse_macro_input!(item as syn::ItemImpl);

    analyze::analyze(arguments, item)
        .map(|model| codegen::generate(&lower::lower(&model)))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Mark a function as a state handler inside a `#[state_machine]` impl block.
///
/// The handler becomes a leaf state: a variant of the generated `State` enum
/// whose fields are the handler's local storage, and a constructor of the same
/// name. The keys are `name`, `superstate`, `entry_action`, `exit_action` and
/// `local_storage(field: Type, ...)`, and the inputs are an optional receiver,
/// event and context followed by local storage references. The keys, their
/// defaults and the inputs are described in the documentation of
/// [`state_machine`](macro@state_machine).
///
/// The enclosing `#[state_machine]` attribute interprets the arguments and
/// removes this attribute from its output. Outside such a block this attribute
/// has no effect: it ignores its arguments and returns the item unchanged.
///
/// # Examples
///
/// This handler declares the variant `State::First { value, unit }` and the
/// constructor `State::first(value, unit)`. The `value` field comes from the
/// handler's input and the `unit` field from the `local_storage` key, which the
/// handler does not take as an input:
///
/// ```ignore
/// #[state(superstate = keypad, entry_action = clear_display, local_storage(unit: char))]
/// fn first(value: &mut i64, event: &Event) -> Outcome<Self> {
///     match event {
///         Event::Digit(Digit(digit)) => {
///             *value = *value * 10 + i64::from(*digit);
///
///             Handled
///         }
///         Event::Clear(_) => Transition(State::first(0, ' ').into(), ()),
///         Event::Plus(_) => Super,
///     }
/// }
/// ```
#[proc_macro_attribute]
pub fn state(
    _arguments: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    item
}

/// Mark a function as a final state inside a `#[state_machine]` impl block.
///
/// A final state is a leaf without behavior. Entering it completes the
/// enclosing superstate, or the machine itself when the final state lies at
/// the top level, so that the machine terminates with
/// `Termination::Completed`. The function is written `fn name() {}`: it takes
/// no inputs, has no return type and has an empty body. Its doc comments are
/// copied to the generated variant, which has no fields. The function is never
/// called, and the generated code allows it to be dead.
///
/// The keys are `name`, which replaces the variant name derived from the
/// function, and `superstate`, which names the enclosing `#[superstate]`. A
/// final state runs no actions, holds no local storage and has no completion
/// of its own, so the `entry_action`, `exit_action`, `local_storage` and
/// `completion` keys are rejected. Dispatch from a final state starts at its
/// superstate, without a dispatch hook for the final state. The keys and their
/// defaults are described in the documentation of
/// [`state_machine`](macro@state_machine).
///
/// The enclosing `#[state_machine]` attribute interprets the arguments and
/// removes this attribute from its output. Outside such a block this attribute
/// has no effect: it ignores its arguments and returns the item unchanged.
///
/// # Examples
///
/// This final state declares the variant `State::Poured {}` and the
/// constructor `State::poured()`. Entering it completes the superstate
/// `pouring`:
///
/// ```ignore
/// /// The cup is full.
/// #[final_state(superstate = pouring)]
/// fn poured() {}
/// ```
#[proc_macro_attribute]
pub fn final_state(
    _arguments: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    item
}

/// Mark a function as a superstate handler inside a `#[state_machine]` impl block.
///
/// The handler becomes a variant of the generated `Superstate` enum. It
/// receives the events that the states below it defer with `Super`, and its
/// local storage inputs are borrowed from the active leaf. The keys are `name`,
/// `superstate`, `entry_action`, `exit_action`, `initial` and
/// `local_storage(field: Type, ...)`. With `initial = ...`, which names an
/// [`#[initial]`](macro@initial) function or gives the target as an expression,
/// the macro generates a constructor `Superstate::name()` that returns a
/// `StateTarget` naming the superstate and entering it at that target's leaf.
/// The keys, their
/// defaults and the inputs are described in the documentation of
/// [`state_machine`](macro@state_machine).
///
/// The enclosing `#[state_machine]` attribute interprets the arguments and
/// removes this attribute from its output. Outside such a block this attribute
/// has no effect: it ignores its arguments and returns the item unchanged.
///
/// # Examples
///
/// ```ignore
/// #[superstate(initial = State::idle(), entry_action = enter_powered)]
/// fn powered(event: &Event) -> Outcome<Self> {
///     match event {
///         Event::Reset(_) => LocalTransition(State::idle().into(), ()),
///         Event::Press(_) => Super,
///     }
/// }
/// ```
#[proc_macro_attribute]
pub fn superstate(
    _arguments: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    item
}

/// Mark an item as a mounted submachine inside a `#[state_machine]` impl block.
///
/// The function is the mount handler. Its name in PascalCase, or the `name`
/// key, is the name of the variants in both generated enums. The keys are
/// `machine` and `field`, which are required, and `factory`, `context`, `name`,
/// `superstate`, `entry_action`, `exit_action` and `exit_point_handler`. The field
/// holds the mounted machine inside the parent's storage, as an
/// `Option<Machine>` that is created and dropped with the mount, or as a plain
/// `Machine` that persists.
/// The keys, their defaults and the inputs are described in the documentation
/// of [`state_machine`](macro@state_machine).
///
/// The enclosing `#[state_machine]` attribute interprets the arguments and
/// removes this attribute from its output. Outside such a block this attribute
/// has no effect: it ignores its arguments and returns the item unchanged.
///
/// # Examples
///
/// ```ignore
/// #[submachine(
///     machine = meter::Meter,
///     field = backup,
///     context = sotu::event::unit_context
/// )]
/// fn backup(event: &Event) -> Outcome<Self> {
///     match event {
///         Event::Close(_) => Transition(State::idle().into(), ()),
///         Event::UseLive(_) | Event::UseBackup(_) | Event::Tick(_) => Super,
///     }
/// }
/// ```
#[proc_macro_attribute]
pub fn submachine(
    _arguments: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    item
}

/// Mark a function as an entry or exit action inside a `#[state_machine]` impl block.
///
/// An action is attached to a node with `entry_action = name` or
/// `exit_action = name` on `#[state]`, `#[superstate]` or `#[submachine]`. It
/// takes no arguments itself. Its inputs are an optional receiver, an optional
/// context, and references to the local storage of the node that names it. The
/// actions of a mount may also take the `submachine` input. An action may be
/// an `async fn`, which makes the machine awaitable.
///
/// The enclosing `#[state_machine]` attribute interprets the arguments and
/// removes this attribute from its output. Outside such a block this attribute
/// has no effect: it ignores its arguments and returns the item unchanged.
///
/// # Examples
///
/// ```ignore
/// #[state(entry_action = enter_on, local_storage(started: bool))]
/// fn on(event: &Event) -> Outcome<Self> {
///     Handled
/// }
///
/// #[action]
/// fn enter_on(&mut self, started: &mut bool) {
///     *started = true;
/// }
/// ```
#[proc_macro_attribute]
pub fn action(
    _arguments: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    item
}

/// Mark a function as a completion function inside a `#[state_machine]` impl block.
///
/// A completion function is attached to a node with `completion = name` on
/// `#[state]` or `#[superstate]`, and several nodes may name the same one. A
/// state completes right after it is entered, and a superstate completes when
/// one of its final states is entered. The machine then calls the completion
/// function of the completing node, within the call that entered the node and
/// before any later event, and processes the returned `Outcome<Self>` like the
/// outcome of a handler: `Handled` keeps the configuration and a transition is
/// taken as a completion transition. A node without a completion function
/// handles its completion.
///
/// The inputs are those of an entry action of the node that names the
/// function: an optional receiver, an optional context, and references to the
/// local storage of that node. A completion function takes no event, no exit
/// point and no `submachine` input. It may be an `async fn`, which makes the
/// machine awaitable.
///
/// The enclosing `#[state_machine]` attribute interprets the arguments and
/// removes this attribute from its output. Outside such a block this attribute
/// has no effect: it ignores its arguments and returns the item unchanged.
///
/// # Examples
///
/// Entering `rinsing` counts the rinse and then moves on to `spinning`:
///
/// ```ignore
/// #[state(completion = rinsed)]
/// fn rinsing(count: &mut u8) -> Outcome<Self> {
///     Super
/// }
///
/// #[completion]
/// fn rinsed(count: &mut u8) -> Outcome<Self> {
///     *count += 1;
///
///     Transition(State::spinning().into(), ())
/// }
/// ```
#[proc_macro_attribute]
pub fn completion(
    _arguments: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    item
}

/// Mark a function as a submachine exit point handler inside a `#[state_machine]`
/// impl block.
///
/// A mount names the exit point handler with `exit_point_handler = name`, and
/// the handler answers the exit values of the mounted machine with an outcome
/// of the parent, such as a transition or one of the parent's own exit points.
/// It takes no arguments itself. Its input of the exit value is passed by value
/// and named `exit_point` unless `exit_point_identifier` renames it, and it may
/// also take the receiver, the context and the `submachine` input. Several
/// mounts may share one exit point handler, and an exit point handler that no
/// mount names is an error.
///
/// The enclosing `#[state_machine]` attribute interprets the arguments and
/// removes this attribute from its output. Outside such a block this attribute
/// has no effect: it ignores its arguments and returns the item unchanged.
///
/// # Examples
///
/// ```ignore
/// #[exit_point_handler]
/// fn door_exited(exit_point: door::DoorExit) -> Outcome<Self> {
///     match exit_point {
///         door::DoorExit::Closed => Transition(State::washing().into(), ()),
///     }
/// }
/// ```
#[proc_macro_attribute]
pub fn exit_point_handler(
    _arguments: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    item
}

/// Mark a function as the effect handler inside a `#[state_machine]` impl block.
///
/// A machine that declares `effect = Type` on `#[state_machine]` declares
/// exactly one effect handler, which runs the effects of its transitions. The
/// attribute takes no arguments. The inputs are an optional receiver (`&self`
/// or `&mut self`), the effect by reference, named `effect` unless
/// `effect_identifier` renames it, and an optional context. The effect handler
/// takes no event, no `submachine`, no exit value and no local storage, so an
/// effect value carries everything it needs from the handler that produced it.
/// An effect handler may be an `async fn`, which makes the machine awaitable.
///
/// The enclosing `#[state_machine]` attribute interprets the arguments and
/// removes this attribute from its output. Outside such a block this attribute
/// has no effect: it ignores its arguments and returns the item unchanged.
///
/// # Examples
///
/// ```ignore
/// #[effect_handler]
/// fn apply(&mut self, effect: &Log) {
///     match effect {
///         Log::Opened => self.opened += 1,
///     }
/// }
/// ```
#[proc_macro_attribute]
pub fn effect_handler(
    _arguments: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    item
}

/// Mark a function as the entry point handler inside a `#[state_machine]` impl
/// block.
///
/// A machine that declares `entry_point = Type` on `#[state_machine]` declares
/// exactly one entry point handler, which turns an entry point into the target
/// of the transition from it together with the effect of that transition, as
/// `(StateTarget<Self>, Effect)`. A machine that mounts it enters it there
/// through the generated constructor `Superstate::name_via(entry_point)`, where
/// `name` is the name of the mount. The attribute takes no arguments. The
/// handler takes only the entry point by value, named `entry_point` unless
/// `entry_point_identifier` renames it. It takes no receiver, context or event
/// and is not an `async fn`, because it runs when the parent builds the target,
/// possibly before the instance exists.
///
/// The enclosing `#[state_machine]` attribute interprets the arguments and
/// removes this attribute from its output. Outside such a block this attribute
/// has no effect: it ignores its arguments and returns the item unchanged.
///
/// # Examples
///
/// ```ignore
/// #[entry_point_handler]
/// fn enter(entry_point: DoorEntry) -> (StateTarget<Self>, DoorEffect) {
///     match entry_point {
///         DoorEntry::Ajar => (State::ajar().into(), DoorEffect::Creak),
///     }
/// }
/// ```
#[proc_macro_attribute]
pub fn entry_point_handler(
    _arguments: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    item
}

/// Mark a function as an initial function inside a `#[state_machine]` impl block.
///
/// An initial function describes an initial transition, the transition into the
/// first state of a composite: it returns the target of the transition together
/// with its effect. `initial = name` on [`state_machine`](macro@state_machine)
/// or [`superstate`](macro@superstate) names it, and exactly one such key names
/// each initial function. It takes no inputs, because an initial transition has
/// no trigger and no guard, it can not be an `async fn`, and it can not define
/// generics of its own. The attribute takes no arguments. How often the function
/// is called is described in the documentation of
/// [`state_machine`](macro@state_machine).
///
/// The enclosing `#[state_machine]` attribute interprets the arguments and
/// removes this attribute from its output. Outside such a block this attribute
/// has no effect: it ignores its arguments and returns the item unchanged.
///
/// # Examples
///
/// ```ignore
/// #[initial]
/// fn start() -> (StateTarget<Self>, Log) {
///     (State::off().into(), Log::Booted)
/// }
/// ```
#[proc_macro_attribute]
pub fn initial(
    _arguments: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    item
}
