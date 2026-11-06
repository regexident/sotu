//! The first stage of `#[state_machine]`: tokens into a syntax model.
//!
//! The stage reads the attribute of the machine, the `impl` block and the
//! attributes of its functions. It decides only what the shape of the tokens
//! decides: the item is an inherent `impl` block, and the keys of an
//! attribute are known and not repeated. The meaning of the keys and the rules
//! for the functions belong to the next stage.
//!
//! The stage removes the attributes that this crate defines from the `impl`
//! block, so that the block can be written out again as the user wrote it.
//! An item that the stage cannot use is returned unchanged with its errors, so
//! that the errors are the only ones that the compiler reports.

use proc_macro2::{Spacing, Span, TokenStream, TokenTree};
use syn::parse::{ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::{
    Attribute, Block, Error, Expr, Ident, ImplItem, Item, ItemImpl, Meta, Path, Signature, Token,
    Type, Visibility, parenthesized, token,
};

// MARK: Keys

/// A key of an attribute, with the function that reads the value after it.
///
/// A table of keys is the only place that names the keys of an attribute. The
/// parser matches against the table, and the message for an unknown key lists
/// the names in it.
struct Key<Setting> {
    name: &'static str,

    /// Reads the tokens after the key and returns the setting that they give.
    parse: fn(ParseStream) -> syn::Result<Setting>,
}

/// The value of a key of `#[state_machine(...)]`.
enum MachineSetting {
    Initial(Expr),
    Event(Declared),
    Context(Declared),
    Effect(Type),
    Error(Type),
    Recovery(Ident),
    ExitPoint(Type),
    Visibility(Visibility),
    Derive(Vec<Path>),
}

/// The keys that `#[state_machine(...)]` accepts.
const MACHINE_KEYS: &[Key<MachineSetting>] = &[
    Key {
        name: "initial",
        parse: |input| Ok(MachineSetting::Initial(equals_then(input)?)),
    },
    Key {
        name: "event",
        parse: |input| Ok(MachineSetting::Event(equals_then(input)?)),
    },
    Key {
        name: "context",
        parse: |input| Ok(MachineSetting::Context(equals_then(input)?)),
    },
    Key {
        name: "effect",
        parse: |input| Ok(MachineSetting::Effect(equals_then(input)?)),
    },
    Key {
        name: "error",
        parse: |input| Ok(MachineSetting::Error(equals_then(input)?)),
    },
    Key {
        name: "recovery",
        parse: |input| Ok(MachineSetting::Recovery(equals_then(input)?)),
    },
    Key {
        name: "exit_point",
        parse: |input| Ok(MachineSetting::ExitPoint(equals_then(input)?)),
    },
    Key {
        name: "visibility",
        parse: |input| Ok(MachineSetting::Visibility(equals_then(input)?)),
    },
    Key {
        name: "derive",
        parse: |input| {
            let traits;

            parenthesized!(traits in input);

            Ok(MachineSetting::Derive(
                Punctuated::<Path, Token![,]>::parse_terminated(&traits)?
                    .into_iter()
                    .collect(),
            ))
        },
    },
];

/// The value of a key of `#[effect(...)]`. The attribute has no keys.
enum EffectSetting {}

/// The keys that `#[effect(...)]` accepts.
const EFFECT_KEYS: &[Key<EffectSetting>] = &[];

/// The value of a key of `#[state(...)]`, `#[composite_state(...)]` or
/// `#[submachine_state(...)]`. Each key but `initial`, `history`, `machine` and
/// `field` names a function of the block.
enum NodeSetting {
    Parent(Ident),
    Entry(Ident),
    Exit(Ident),
    Completion(Ident),
    /// The expression is boxed because it is much larger than a name.
    Initial(Box<Expr>),
    /// The value is boxed because it can hold an expression.
    History(Box<History>),
    /// The type of the child machine of a submachine state. The type is boxed
    /// because it is much larger than a name.
    Machine(Box<Type>),
    /// The field of the parent that holds the child machine.
    Field(Ident),
}

/// The kind of history that a composite state records.
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub(crate) enum HistoryKind {
    /// The composite state records the direct substate that was active.
    Shallow,

    /// The composite state records the leaf that was active.
    Deep,
}

/// The value of the key `history`.
#[derive(Clone)]
pub(crate) struct History {
    pub(crate) kind: HistoryKind,

    /// The expression of the default history target, if the value has one.
    pub(crate) default: Option<Expr>,
}

/// The keys that `#[state(...)]` accepts.
const STATE_KEYS: &[Key<NodeSetting>] = &[PARENT_KEY, ENTRY_KEY, EXIT_KEY, COMPLETION_KEY];

/// The keys that `#[submachine_state(...)]` accepts. The keys `machine` and
/// `field` are the ones that only a submachine state has.
const SUBMACHINE_KEYS: &[Key<NodeSetting>] = &[
    PARENT_KEY,
    ENTRY_KEY,
    EXIT_KEY,
    COMPLETION_KEY,
    Key {
        name: "machine",
        parse: |input| Ok(NodeSetting::Machine(Box::new(equals_then(input)?))),
    },
    Key {
        name: "field",
        parse: |input| Ok(NodeSetting::Field(equals_then(input)?)),
    },
];

/// The keys that `#[final_state(...)]` accepts. A final state has no behavior,
/// so that it can only be placed in a region.
const FINAL_KEYS: &[Key<NodeSetting>] = &[PARENT_KEY];

/// The keys that `#[choice(...)]` accepts. A choice has no behavior and no
/// region, so that it can only be placed in a region.
const CHOICE_KEYS: &[Key<NodeSetting>] = &[PARENT_KEY];

/// The keys that a table refuses with a message of their own, instead of the
/// message for an unknown key.
///
/// A refused key is no accepted key, so that the message for an unknown key does
/// not list it.
struct Refusal {
    /// The kind of vertex that has no such key, as the message names it.
    subject: &'static str,

    /// The names of the refused keys.
    keys: &'static [&'static str],
}

impl Refusal {
    /// Returns the error for `key`, or `None` if the table does not refuse it.
    fn error(&self, key: &Ident) -> Option<Error> {
        self.keys.iter().any(|name| key == name).then(|| {
            Error::new(
                key.span(),
                format!("A {} has no `{key}`. Remove the key `{key}`.", self.subject),
            )
        })
    }
}

// uml[impl sm.meta.final-state-no-exit-behavior]
// uml[impl sm.meta.final-state-no-submachine]
// uml[impl sm.meta.final-state-no-entry-behavior]
/// The keys that a final state refuses. A final state has no behavior, no
/// region and no submachine, so that these keys have no meaning for it.
const FINAL_REFUSAL: Refusal = Refusal {
    subject: "final state",
    keys: &[
        "entry",
        "exit",
        "completion",
        "initial",
        "history",
        "machine",
    ],
};

/// The keys that `#[composite_state(...)]` accepts.
const COMPOSITE_KEYS: &[Key<NodeSetting>] = &[
    PARENT_KEY,
    ENTRY_KEY,
    EXIT_KEY,
    COMPLETION_KEY,
    Key {
        name: "initial",
        parse: |input| Ok(NodeSetting::Initial(Box::new(equals_then(input)?))),
    },
    HISTORY_KEY,
];

// uml[impl sm.pseudo.deep-history-placement]
// uml[impl sm.pseudo.shallow-history-placement]
// uml[impl sm.meta.region-single-deep-history]
// uml[impl sm.meta.region-single-shallow-history]
// uml[impl sm.meta.history-single-outgoing]
/// The key `history`, which only a composite state accepts.
///
/// A composite state owns one region. The key has one value, and a second key
/// is an error. The region therefore has at most one history, and so at most
/// one history of each kind. The value has room for one default history
/// target, which is the one outgoing transition of the history. The attributes
/// of the other vertices do not have the key, so that only a composite state
/// can have a history.
const HISTORY_KEY: Key<NodeSetting> = Key {
    name: "history",
    parse: |input| Ok(NodeSetting::History(Box::new(parse_history(input)?))),
};

/// The message for a value of the key `history` that is not a kind of history.
const HISTORY_KIND_MESSAGE: &str = "Expected `shallow` or `deep`. \
     Write the value as `shallow`, `deep`, `shallow(target)` or `deep(target)`.";

/// Reads `= shallow`, `= deep`, `= shallow(target)` or `= deep(target)`.
fn parse_history(input: ParseStream) -> syn::Result<History> {
    input.parse::<Token![=]>()?;

    if !input.peek(Ident) {
        return Err(input.error(HISTORY_KIND_MESSAGE));
    }

    let kind: Ident = input.parse()?;
    let kind = if kind == "shallow" {
        HistoryKind::Shallow
    } else if kind == "deep" {
        HistoryKind::Deep
    } else {
        return Err(Error::new(kind.span(), HISTORY_KIND_MESSAGE));
    };
    let default = if input.peek(token::Paren) {
        let target;

        parenthesized!(target in input);

        let expression: Expr = target.parse()?;

        if !target.is_empty() {
            let error = target
                .error("A history has one default target. Remove the tokens after the expression.");

            // The parser reports tokens that it has not read in place of the
            // error above.
            target.parse::<TokenStream>()?;

            return Err(error);
        }

        Some(expression)
    } else {
        None
    };

    Ok(History { kind, default })
}

const PARENT_KEY: Key<NodeSetting> = Key {
    name: "parent",
    parse: |input| Ok(NodeSetting::Parent(equals_then(input)?)),
};

const ENTRY_KEY: Key<NodeSetting> = Key {
    name: "entry",
    parse: |input| Ok(NodeSetting::Entry(equals_then(input)?)),
};

const EXIT_KEY: Key<NodeSetting> = Key {
    name: "exit",
    parse: |input| Ok(NodeSetting::Exit(equals_then(input)?)),
};

const COMPLETION_KEY: Key<NodeSetting> = Key {
    name: "completion",
    parse: |input| Ok(NodeSetting::Completion(equals_then(input)?)),
};

/// A type that a key declares, with the name of the parameter that carries it.
///
/// The form `Type` leaves the name to its default. The form `name: Type` gives
/// the name.
pub(crate) struct Declared {
    /// The name that a parameter of a function has to use, if the key gives it.
    pub(crate) identifier: Option<Ident>,

    /// The type that the key declares.
    pub(crate) ty: Type,
}

impl syn::parse::Parse for Declared {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        // A path such as `a::B` also starts with an identifier and a colon, so
        // the identifier form needs a single colon.
        let identifier = if input.peek(Ident) && input.peek2(Token![:]) && !input.peek2(Token![::])
        {
            let identifier = input.parse()?;

            input.parse::<Token![:]>()?;

            Some(identifier)
        } else {
            None
        };

        Ok(Self {
            identifier,
            ty: input.parse()?,
        })
    }
}

/// Reads `= value`.
fn equals_then<T: syn::parse::Parse>(input: ParseStream) -> syn::Result<T> {
    input.parse::<Token![=]>()?;

    input.parse()
}

// MARK: Model

/// The result of the stage.
pub(crate) enum Parsed {
    /// An inherent `impl` block that the next stage can analyze.
    ///
    /// The syntax is boxed because it is much larger than a rejected item.
    Impl(Box<Syntax>),

    /// An item that the next stage cannot use, with the reason.
    Rejected {
        item: TokenStream,
        errors: Vec<Error>,
    },
}

/// The `impl` block of a machine and the errors that the stage found in it.
pub(crate) struct Syntax {
    /// The keys of the attribute of the machine.
    pub(crate) arguments: Arguments,

    /// The block without the attributes that this crate defines.
    pub(crate) item: ItemImpl,

    /// The functions of the block, in source order.
    pub(crate) functions: Vec<Function>,

    /// The errors in the attribute of the machine and in the attributes of
    /// its functions.
    pub(crate) errors: Vec<Error>,
}

/// The keys of `#[state_machine(...)]`.
pub(crate) struct Arguments {
    /// The place of the attribute, for the errors that belong to the attribute
    /// as a whole.
    pub(crate) span: Span,

    /// The value of the key `initial`, if the attribute has it.
    pub(crate) initial: Option<Expr>,

    /// The value of the key `event`, if the attribute has it.
    pub(crate) event: Option<Declared>,

    /// The value of the key `context`, if the attribute has it.
    pub(crate) context: Option<Declared>,

    /// The value of the key `effect`, if the attribute has it.
    pub(crate) effect: Option<Keyed<Type>>,

    /// The value of the key `error`, if the attribute has it.
    pub(crate) error: Option<Type>,

    /// The function that the key `recovery` names, if the attribute has it.
    pub(crate) recovery: Option<Keyed<Ident>>,

    /// The value of the key `exit_point`, if the attribute has it.
    pub(crate) exit_point: Option<Type>,

    /// The value of the key `visibility`, if the attribute has it.
    pub(crate) visibility: Option<Visibility>,

    /// The traits of the key `derive`, if the attribute has it.
    pub(crate) derive: Option<Vec<Path>>,

    /// The keys whose values are not valid. The stage has reported each of
    /// them, and the analysis does not report them again as missing.
    pub(crate) malformed: Vec<Ident>,
}

/// The value of a key together with the key, for the errors that belong to the
/// key and not to its value.
pub(crate) struct Keyed<T> {
    pub(crate) key: Ident,
    pub(crate) value: T,
}

impl Arguments {
    /// Reads the keys of the attribute. The place of the attribute is the place
    /// of the call.
    fn read(attribute: TokenStream, errors: &mut Vec<Error>) -> Self {
        let mut arguments = Self {
            span: Span::call_site(),
            initial: None,
            event: None,
            context: None,
            visibility: None,
            derive: None,
            effect: None,
            error: None,
            recovery: None,
            exit_point: None,
            malformed: Vec::new(),
        };

        for Entry { key, setting } in parse_entries(attribute, MACHINE_KEYS, errors) {
            let Some(setting) = setting else {
                arguments.malformed.push(key);

                continue;
            };

            match setting {
                MachineSetting::Initial(initial) => arguments.initial = Some(initial),
                MachineSetting::Event(event) => arguments.event = Some(event),
                MachineSetting::Context(context) => arguments.context = Some(context),
                MachineSetting::Effect(ty) => arguments.effect = Some(Keyed { key, value: ty }),
                MachineSetting::Error(error) => arguments.error = Some(error),
                MachineSetting::Recovery(function) => {
                    arguments.recovery = Some(Keyed {
                        key,
                        value: function,
                    });
                }
                MachineSetting::ExitPoint(ty) => arguments.exit_point = Some(ty),
                MachineSetting::Visibility(visibility) => arguments.visibility = Some(visibility),
                MachineSetting::Derive(derive) => arguments.derive = Some(derive),
            }
        }

        arguments
    }
}

/// A function of the `impl` block.
pub(crate) struct Function {
    pub(crate) signature: Signature,

    /// The body of the function. The analysis checks that the body of a final
    /// state is empty.
    pub(crate) body: Block,

    /// The vertex that the function declares, if it carries the attribute of a
    /// vertex. A function declares one vertex at most.
    pub(crate) vertex: Option<Vertex>,

    /// The attributes `#[effect]` of the function. A valid function has at most
    /// one.
    pub(crate) effect: Vec<Attribute>,
}

/// The vertex that an attribute of a function declares, with its keys.
pub(crate) enum Vertex {
    /// A simple state, from `#[state]`.
    State(NodeKeys),

    /// A composite state, from `#[composite_state]`. The attribute is boxed
    /// because it is much larger than the keys of a simple state.
    Composite(Box<CompositeAttribute>),

    /// A submachine state, from `#[submachine_state]`. The attribute is boxed
    /// because it is much larger than the keys of a simple state.
    Submachine(Box<SubmachineAttribute>),

    /// A final state, from `#[final_state]`.
    Final {
        /// The composite state that contains the final state.
        parent: Option<Ident>,
    },

    /// A choice, from `#[choice]`.
    Choice {
        /// The composite state that contains the choice.
        parent: Option<Ident>,
    },
}

/// The keys that every kind of state accepts. Each key names a function of the
/// block.
#[derive(Default)]
pub(crate) struct NodeKeys {
    /// The composite state that contains this state.
    pub(crate) parent: Option<Ident>,
    pub(crate) entry: Option<Ident>,
    pub(crate) exit: Option<Ident>,
    pub(crate) completion: Option<Ident>,
}

/// The attribute `#[composite_state(...)]`.
pub(crate) struct CompositeAttribute {
    /// The attribute as a whole, for the errors that belong to it.
    pub(crate) attribute: Attribute,
    pub(crate) keys: NodeKeys,

    /// The value of the key `initial`, if the attribute has it.
    pub(crate) initial: Option<Expr>,

    /// Whether the key `initial` has a value that is not valid. The stage has
    /// reported the value, and the analysis does not report the key again as
    /// missing.
    pub(crate) initial_malformed: bool,

    /// The value of the key `history`, if the attribute has a valid one. A
    /// value that is not valid is reported by the stage, and the state then has
    /// no history.
    pub(crate) history: Option<History>,
}

/// The attribute `#[submachine_state(...)]`.
pub(crate) struct SubmachineAttribute {
    /// The attribute as a whole, for the errors that belong to it.
    pub(crate) attribute: Attribute,
    pub(crate) keys: NodeKeys,

    /// The value of the key `machine`, if the attribute has a valid one.
    pub(crate) machine: Option<Type>,

    /// The value of the key `field`, if the attribute has a valid one.
    pub(crate) field: Option<Ident>,

    /// Whether the key `machine` has a value that is not valid. The stage has
    /// reported the value, and the analysis does not report the key again as
    /// missing.
    pub(crate) machine_malformed: bool,

    /// Whether the key `field` has a value that is not valid. The stage has
    /// reported the value, and the analysis does not report the key again as
    /// missing.
    pub(crate) field_malformed: bool,
}

// MARK: Parse

/// Parses the attribute of the machine and the item that carries it.
pub(crate) fn parse(attribute: TokenStream, item: TokenStream) -> Parsed {
    let parsed = match syn::parse2::<Item>(item.clone()) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Parsed::Rejected {
                item,
                errors: vec![error],
            };
        }
    };
    let mut item_impl = match parsed {
        Item::Impl(item_impl) if item_impl.trait_.is_none() => item_impl,
        other => {
            return Parsed::Rejected {
                item,
                errors: vec![Error::new_spanned(
                    other,
                    "Expected an inherent `impl` block. \
                     Apply `#[state_machine]` to an `impl` block without a trait.",
                )],
            };
        }
    };
    let mut errors = Vec::new();

    let arguments = Arguments::read(attribute, &mut errors);
    let mut functions = Vec::new();

    for member in &mut item_impl.items {
        let ImplItem::Fn(function) = member else {
            continue;
        };
        let mut vertex = None;
        let mut effect = Vec::new();

        function.attrs.retain(|attribute| {
            if attribute.path().is_ident("effect") {
                read_attribute(attribute, "effect", EFFECT_KEYS, None, &mut errors);
                effect.push(attribute.clone());

                return false;
            }

            let read = if attribute.path().is_ident("state") {
                Vertex::State(
                    read_node_keys(attribute, "state", STATE_KEYS, None, &mut errors).keys,
                )
            } else if attribute.path().is_ident("composite_state") {
                let read = read_node_keys(
                    attribute,
                    "composite_state",
                    COMPOSITE_KEYS,
                    None,
                    &mut errors,
                );

                Vertex::Composite(Box::new(CompositeAttribute {
                    attribute: attribute.clone(),
                    keys: read.keys,
                    initial: read.initial,
                    initial_malformed: read.initial_malformed,
                    history: read.history,
                }))
            } else if attribute.path().is_ident("submachine_state") {
                let read = read_node_keys(
                    attribute,
                    "submachine_state",
                    SUBMACHINE_KEYS,
                    None,
                    &mut errors,
                );

                Vertex::Submachine(Box::new(SubmachineAttribute {
                    attribute: attribute.clone(),
                    keys: read.keys,
                    machine: read.machine,
                    field: read.field,
                    machine_malformed: read.machine_malformed,
                    field_malformed: read.field_malformed,
                }))
            } else if attribute.path().is_ident("final_state") {
                Vertex::Final {
                    parent: read_node_keys(
                        attribute,
                        "final_state",
                        FINAL_KEYS,
                        Some(&FINAL_REFUSAL),
                        &mut errors,
                    )
                    .keys
                    .parent,
                }
            } else if attribute.path().is_ident("choice") {
                Vertex::Choice {
                    parent: read_node_keys(attribute, "choice", CHOICE_KEYS, None, &mut errors)
                        .keys
                        .parent,
                }
            } else {
                return true;
            };

            if vertex.is_some() {
                errors.push(Error::new_spanned(
                    attribute,
                    "A function declares one vertex. \
                     Remove this attribute, or move it to another function.",
                ));
            } else {
                vertex = Some(read);
            }

            false
        });

        functions.push(Function {
            signature: function.sig.clone(),
            body: function.block.clone(),
            vertex,
            effect,
        });
    }

    Parsed::Impl(Box::new(Syntax {
        arguments,
        item: item_impl,
        functions,
        errors,
    }))
}

/// The keys that the attribute of a state gives.
struct NodeRead {
    keys: NodeKeys,

    /// The value of the key `initial`. Only the table of a composite state
    /// accepts the key.
    initial: Option<Expr>,

    /// Whether the key `initial` has a value that is not valid. The stage has
    /// reported the value, and the analysis does not report the key again as
    /// missing.
    initial_malformed: bool,

    /// The value of the key `history`. Only the table of a composite state
    /// accepts the key.
    history: Option<History>,

    /// The value of the key `machine`. Only the table of a submachine state
    /// accepts the key.
    machine: Option<Type>,

    /// The value of the key `field`. Only the table of a submachine state
    /// accepts the key.
    field: Option<Ident>,

    /// Whether the key `machine` has a value that is not valid.
    machine_malformed: bool,

    /// Whether the key `field` has a value that is not valid.
    field_malformed: bool,
}

/// Reads the keys of the attribute of a state.
fn read_node_keys(
    attribute: &Attribute,
    name: &str,
    keys: &[Key<NodeSetting>],
    refusal: Option<&Refusal>,
    errors: &mut Vec<Error>,
) -> NodeRead {
    let mut read = NodeRead {
        keys: NodeKeys::default(),
        initial: None,
        initial_malformed: false,
        history: None,
        machine: None,
        field: None,
        machine_malformed: false,
        field_malformed: false,
    };

    for entry in read_attribute(attribute, name, keys, refusal, errors) {
        let Some(setting) = entry.setting else {
            read.initial_malformed |= entry.key == "initial";
            read.machine_malformed |= entry.key == "machine";
            read.field_malformed |= entry.key == "field";

            continue;
        };

        match setting {
            NodeSetting::Parent(function) => read.keys.parent = Some(function),
            NodeSetting::Entry(function) => read.keys.entry = Some(function),
            NodeSetting::Exit(function) => read.keys.exit = Some(function),
            NodeSetting::Completion(function) => read.keys.completion = Some(function),
            NodeSetting::Initial(expression) => read.initial = Some(*expression),
            NodeSetting::History(history) => read.history = Some(*history),
            NodeSetting::Machine(machine) => read.machine = Some(*machine),
            NodeSetting::Field(field) => read.field = Some(field),
        }
    }

    read
}

/// Reads the keys of an attribute of this crate that is written as `#[name]` or
/// as `#[name(key = value, ...)]`, and reports a value with `=`.
fn read_attribute<Setting>(
    attribute: &Attribute,
    name: &str,
    keys: &[Key<Setting>],
    refusal: Option<&Refusal>,
    errors: &mut Vec<Error>,
) -> Vec<Entry<Setting>> {
    match &attribute.meta {
        Meta::Path(_) => Vec::new(),
        Meta::List(list) => parse_refusing(list.tokens.clone(), keys, refusal, errors),
        Meta::NameValue(_) => {
            errors.push(Error::new_spanned(
                attribute,
                format!("This attribute takes no value with `=`. Write `#[{name}]`."),
            ));

            Vec::new()
        }
    }
}

// MARK: Entries

/// One key of an attribute with the setting that its value gives.
struct Entry<Setting> {
    key: Ident,

    /// The setting, or `None` if the value is not valid. The stage has then
    /// reported the value already.
    setting: Option<Setting>,
}

/// Parses a list of keys with their values and reports each key that is not in
/// `keys`, each key that is repeated, and each value that is not valid.
///
/// The entries that remain are returned in source order. The errors are in
/// source order too. The parser reads the tokens of an entry that it cannot use
/// as far as the next comma, so that the keys after it are still checked.
fn parse_entries<Setting>(
    tokens: TokenStream,
    keys: &[Key<Setting>],
    errors: &mut Vec<Error>,
) -> Vec<Entry<Setting>> {
    parse_refusing(tokens, keys, None, errors)
}

/// Parses a list of keys as `parse_entries` does, and reports each key that
/// `refusal` names with the message of the refusal instead of the message for
/// an unknown key.
fn parse_refusing<Setting>(
    tokens: TokenStream,
    keys: &[Key<Setting>],
    refusal: Option<&Refusal>,
    errors: &mut Vec<Error>,
) -> Vec<Entry<Setting>> {
    let found = match (|input: ParseStream| Ok(read_entries(input, keys))).parse2(tokens) {
        Ok(found) => found,
        Err(error) => {
            errors.push(error);

            return Vec::new();
        }
    };
    let mut kept: Vec<Entry<Setting>> = Vec::new();

    for read in found {
        let (key, setting) = match read {
            Read::Known(key, setting) => (key, Some(setting)),
            Read::Malformed(key, error) => {
                errors.push(error);

                (key, None)
            }
            Read::Unknown(key) => {
                errors.push(
                    refusal
                        .and_then(|refusal| refusal.error(&key))
                        .unwrap_or_else(|| unknown_key(&key, keys)),
                );

                continue;
            }
            Read::Stray(error) => {
                errors.push(error);

                continue;
            }
        };

        if kept.iter().any(|earlier| earlier.key == key) {
            errors.push(Error::new(
                key.span(),
                format!("Duplicate key `{key}`. Give each key one value only."),
            ));

            continue;
        }

        kept.push(Entry { key, setting });
    }

    kept
}

/// An item of a list of keys, as the parser reads it.
enum Read<Setting> {
    /// A key of the table with the setting that its value gives.
    Known(Ident, Setting),

    /// A key of the table whose value is not valid, with the error.
    Malformed(Ident, Error),

    /// A key that the table does not have.
    Unknown(Ident),

    /// Tokens that are no key, or that follow a value without a comma.
    Stray(Error),
}

/// Reads the keys with their values.
///
/// An entry that the parser cannot use does not stop the list. The parser skips
/// to the next comma and reads on, so that one mistake does not hide the keys
/// after it or give the analysis a missing key that the user wrote.
fn read_entries<Setting>(input: ParseStream, keys: &[Key<Setting>]) -> Vec<Read<Setting>> {
    let mut found = Vec::new();

    while !input.is_empty() {
        match input.parse::<Ident>() {
            Err(error) => found.push(Read::Stray(error)),
            Ok(key) => match keys.iter().find(|candidate| key == candidate.name) {
                Some(known) => match (known.parse)(input) {
                    Ok(setting) => {
                        found.push(Read::Known(key, setting));

                        if !input.is_empty() && !input.peek(Token![,]) {
                            found.push(Read::Stray(input.error("expected `,`")));
                        }
                    }
                    Err(error) => found.push(Read::Malformed(key, error)),
                },
                None => found.push(Read::Unknown(key)),
            },
        }

        // The cursor can rest inside the entry, after an error or after the
        // value of an unknown key.
        skip_entry(input);
    }

    found
}

/// Reads the tokens up to the end of the entry: the next comma that is not
/// inside a pair of angle brackets, or the end of the input. The comma is read
/// too.
///
/// A value such as `Type<A, B>` has a comma that does not end the entry.
/// The angle brackets are no delimiters of a group, so that the function
/// counts them. A `>` that belongs to `->` or `=>` does not count.
fn skip_entry(input: ParseStream) {
    let mut depth = 0_usize;
    let mut joined = false;

    while let Ok(tree) = input.parse::<TokenTree>() {
        let mut arrow = false;

        if let TokenTree::Punct(punct) = &tree {
            match punct.as_char() {
                ',' if depth == 0 => break,
                '<' => depth += 1,
                '>' if !joined => depth = depth.saturating_sub(1),
                '-' | '=' => arrow = punct.spacing() == Spacing::Joint,
                _ => {}
            }
        }

        joined = arrow;
    }
}

/// Returns the error for a key that an attribute does not accept.
///
/// The message lists the accepted keys. The same table that the parser matches
/// against gives the list.
fn unknown_key<Setting>(key: &Ident, keys: &[Key<Setting>]) -> Error {
    let list = keys
        .iter()
        .map(|key| format!("`{}`", key.name))
        .collect::<Vec<_>>()
        .join(", ");
    let advice = if keys.is_empty() {
        "This attribute has no keys.".to_owned()
    } else {
        format!("The accepted keys are {list}.")
    };

    Error::new(key.span(), format!("Unknown key `{key}`. {advice}"))
}

#[cfg(test)]
mod tests;
