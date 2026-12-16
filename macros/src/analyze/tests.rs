use proptest::prop_assert_eq;
use quote::quote;
use test_strategy::proptest;

use super::*;

fn ident(name: &str) -> Ident {
    Ident::new(name, Span::call_site())
}

fn arguments() -> MachineArgs {
    syn::parse_str("initial = State::on()").unwrap()
}

fn model(item: ItemImpl) -> Model {
    match analyze(arguments(), item) {
        Ok(model) => model,
        Err(error) => panic!("analysis failed: {error}"),
    }
}

fn names() -> InputNames {
    InputNames {
        event: ident("event"),
        context: ident("context"),
        submachine: ident("submachine"),
        exit: ident("exit_point"),
        effect: ident("effect"),
        entry: ident("entry_point"),
    }
}

fn nodes(mut item: ItemImpl) -> Nodes {
    match collect_nodes(&mut item, &names()) {
        (nodes, None) => nodes,
        (_, Some(error)) => panic!("classification failed: {error}"),
    }
}

fn messages(errors: Option<syn::Error>) -> Vec<String> {
    errors
        .into_iter()
        .flat_map(syn::Error::into_iter)
        .map(|error| error.to_string())
        .collect()
}

#[test]
fn pascal_case_joins_words() {
    assert_eq!(pascal_case(&ident("door_open")), ident("DoorOpen"));
    assert_eq!(pascal_case(&ident("a")), ident("A"));
}

#[proptest]
fn snake_case_splits_words(#[strategy("[a-z]{1,6}(_[a-z]{1,6}){0,3}")] name: String) {
    prop_assert_eq!(snake_case(&pascal_case(&ident(&name))), ident(&name));
}

#[test]
fn state_inputs_are_classified() {
    let model = model(parse_quote! {
        impl Switch {
            #[state]
            fn on(&mut self, event: &Event) -> Outcome<State> {
                Handled
            }

            #[state]
            fn off(event: &Event) -> Outcome<State> {
                Handled
            }
        }
    });

    assert_eq!(
        model.states[0].inputs,
        [InputKind::Receiver, InputKind::Event]
    );
    assert_eq!(model.states[1].inputs, [InputKind::Event]);
}

#[test]
fn event_type_is_inferred_from_handlers() {
    let model = model(parse_quote! {
        impl Switch {
            #[state]
            fn on(&mut self) -> Outcome<State> {
                Handled
            }

            #[state]
            fn off(&mut self, event: &Event) -> Outcome<State> {
                Handled
            }
        }
    });

    let event_type = model.event_type;

    assert_eq!(quote!(#event_type).to_string(), "Event");
}

#[test]
fn event_type_defaults_to_unit() {
    let model = model(parse_quote! {
        impl Ticker {
            #[state]
            fn on(&mut self) -> Outcome<State> {
                Handled
            }
        }
    });

    let event_type = model.event_type;

    assert_eq!(quote!(#event_type).to_string(), "()");
}

#[test]
fn context_input_is_classified() {
    let arguments: MachineArgs =
        syn::parse_str("initial = State::on(), context = Sink<'ctx, 'data>").unwrap();

    let item: ItemImpl = parse_quote! {
        impl Writer {
            #[state]
            fn on(context: &mut Sink<'_, '_>, event: &Event) -> Outcome<State> {
                Handled
            }
        }
    };

    let model = match analyze(arguments, item) {
        Ok(model) => model,
        Err(error) => panic!("analysis failed: {error}"),
    };

    assert_eq!(
        model.states[0].inputs,
        [InputKind::Context, InputKind::Event]
    );
}

#[test]
fn renamed_identifiers_classify_inputs() {
    let arguments: MachineArgs = syn::parse_str(
        "initial = State::on(), context = Sink<'ctx, 'data>, event_identifier = input, \
         context_identifier = sink",
    )
    .unwrap();

    let item: ItemImpl = parse_quote! {
        impl Writer {
            #[state]
            fn on(input: &Event, sink: &mut Sink<'_, '_>) -> Outcome<State> {
                Handled
            }
        }
    };

    let model = match analyze(arguments, item) {
        Ok(model) => model,
        Err(error) => panic!("analysis failed: {error}"),
    };

    assert_eq!(
        model.states[0].inputs,
        [InputKind::Event, InputKind::Context]
    );
    assert_eq!(model.event_identifier, ident("input"));
    assert_eq!(model.context_identifier, ident("sink"));
}

#[test]
fn context_type_defaults_to_unit() {
    let model = model(parse_quote! {
        impl Ticker {
            #[state]
            fn on(&mut self) -> Outcome<State> {
                Handled
            }
        }
    });

    let context_type = model.context_type;

    assert_eq!(quote!(#context_type).to_string(), "()");
}

#[test]
fn exit_type_defaults_to_infallible() {
    let model = model(parse_quote! {
        impl Ticker {
            #[state]
            fn on(&mut self) -> Outcome<State> {
                Handled
            }
        }
    });

    let exit_point_type = model.exit_point_type;

    assert_eq!(
        quote!(#exit_point_type).to_string(),
        ":: core :: convert :: Infallible"
    );
}

#[test]
fn type_options_default_to_state_and_superstate() {
    let model = model(parse_quote! {
        impl Ticker {
            #[state]
            fn on(&mut self) -> Outcome<State> {
                Handled
            }
        }
    });

    let visibility = model.visibility;

    assert_eq!(quote!(#visibility).to_string(), "pub");
    assert_eq!(model.state_type.name, ident("State"));
    assert!(!model.state_type.custom);
    assert!(model.state_type.derives.is_empty());
    assert_eq!(model.superstate_type.name, ident("Superstate"));
    assert!(!model.superstate_type.custom);
    assert!(model.superstate_type.derives.is_empty());
}

#[test]
fn missing_initial_is_reported() {
    let arguments: MachineArgs = syn::parse_str("").unwrap();

    let item: ItemImpl = parse_quote! {
        impl Switch {
            #[state]
            fn on(&mut self) -> Outcome<State> {
                Handled
            }
        }
    };

    let message = match analyze(arguments, item) {
        Ok(_) => panic!("a machine without `initial` should be rejected"),
        Err(error) => error.to_string(),
    };

    assert!(
        message.starts_with("no initial state defined"),
        "unexpected message: {message}"
    );
}

#[test]
fn states_keep_declaration_order() {
    let model = model(parse_quote! {
        impl Switch {
            #[state]
            fn b(&mut self) -> Outcome<State> {
                Handled
            }

            #[state]
            fn a(&mut self) -> Outcome<State> {
                Handled
            }
        }
    });

    let variants: Vec<String> = model
        .states
        .iter()
        .map(|state| state.variant.to_string())
        .collect();

    assert_eq!(variants, ["B", "A"]);
}

#[test]
fn reference_inputs_become_local_storage() {
    let model = model(parse_quote! {
        impl Counter {
            #[state]
            fn on(&mut self, counter: &mut u32, event: &Event) -> Outcome<State> {
                Handled
            }
        }
    });

    let state = &model.states[0];

    let [
        InputKind::Receiver,
        InputKind::LocalStorage {
            name,
            ty,
            mutable,
            default,
        },
        InputKind::Event,
    ] = state.inputs.as_slice()
    else {
        panic!("the inputs should be a receiver, local storage and `event`");
    };

    assert_eq!(*name, ident("counter"));
    assert_eq!(quote!(#ty).to_string(), "u32");
    assert!(*mutable);
    assert_eq!(*default, None);

    let [field] = state.fields.as_slice() else {
        panic!("the state should have one field");
    };

    let field_type = &field.ty;

    assert_eq!(field.name, ident("counter"));
    assert_eq!(quote!(#field_type).to_string(), "u32");
}

#[test]
fn default_attributes_are_recorded() {
    let model = model(parse_quote! {
        impl Counter {
            #[state]
            fn on(#[default] lit: &mut bool, #[default = 3] level: &u8) -> Outcome<State> {
                Handled
            }
        }
    });

    let state = &model.states[0];

    assert_eq!(state.fields[0].default, Some(DefaultValue::Default));

    let Some(DefaultValue::Expr(level)) = &state.fields[1].default else {
        panic!("`level` should have an expression default");
    };

    assert_eq!(quote!(#level).to_string(), "3");

    let ImplItem::Fn(function) = &model.item.items[0] else {
        panic!("the handler should stay a function");
    };

    let emitted = &function.sig;

    assert_eq!(
        quote!(#emitted).to_string(),
        "fn on (lit : & mut bool , level : & u8) -> Outcome < State >"
    );
}

#[test]
fn local_storage_key_appends_fields() {
    let model = model(parse_quote! {
        impl Counter {
            #[state(local_storage(started: bool))]
            fn on(counter: &mut u32, #[default] lit: &mut bool) -> Outcome<State> {
                Handled
            }
        }
    });

    let fields: Vec<String> = model.states[0]
        .fields
        .iter()
        .map(|field| field.name.to_string())
        .collect();

    assert_eq!(fields, ["counter", "lit", "started"]);
}

#[test]
fn name_override_sets_variant_and_constructor() {
    let model = model(parse_quote! {
        impl Door {
            #[state(name = DoorOpen)]
            fn waiting() -> Outcome<State> {
                Handled
            }
        }
    });

    let state = &model.states[0];

    assert_eq!(state.handler, ident("waiting"));
    assert_eq!(state.variant, ident("DoorOpen"));
    assert_eq!(state.constructor, ident("door_open"));
}

#[test]
fn unknown_entry_action_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Door {
            #[state(entry_action = missing)]
            fn waiting() -> Outcome<State> {
                Handled
            }

            #[action]
            fn present() {}
        }
    };

    let message = match analyze(arguments(), item) {
        Ok(_) => panic!("an unknown entry action should be rejected"),
        Err(error) => error.to_string(),
    };

    assert!(
        message.starts_with("entry action not found"),
        "unexpected message: {message}"
    );
}

#[test]
fn duplicate_variant_is_reported() {
    let nodes = nodes(parse_quote! {
        impl Lamp {
            #[state]
            fn idle() -> Outcome<State> {
                Handled
            }

            #[state(name = Idle)]
            fn waiting() -> Outcome<State> {
                Handled
            }
        }
    });

    let mut errors = None;

    check_duplicate_variants(
        &nodes.states,
        &nodes.superstates,
        &nodes.mounts,
        &mut errors,
    );

    assert_eq!(messages(errors), ["duplicate variant `Idle`"]);
}

#[test]
fn handler_generics_are_reported() {
    let state: ImplItemFn = parse_quote! {
        fn on<T>(event: &Event) -> Outcome<State> {
            Handled
        }
    };

    let superstate: ImplItemFn = parse_quote! {
        fn group<'a>() -> Outcome<State> {
            Super
        }
    };

    let mut errors = None;

    check_generics(&state, Role::State, &mut errors);
    check_generics(&superstate, Role::Superstate, &mut errors);

    assert_eq!(
        messages(errors),
        [
            "state handlers can not define their generics themselves",
            "superstate handlers can not define their generics themselves",
        ]
    );
}

#[test]
fn action_generics_are_reported() {
    let action: ImplItemFn = parse_quote! {
        fn prepare<const N: usize>(counter: &mut u32) {}
    };

    let plain: ImplItemFn = parse_quote! {
        fn reset(counter: &mut u32) where Self: Sized {}
    };

    let mut errors = None;

    check_generics(&action, Role::Action, &mut errors);
    check_generics(&plain, Role::Action, &mut errors);

    assert_eq!(
        messages(errors),
        ["actions can not define their generics themselves"]
    );
}

#[test]
fn exit_point_handler_generics_are_reported() {
    let generic: ImplItemFn = parse_quote! {
        fn door_exited<T>(exit_point: DoorExit) -> Outcome<State> {
            Handled
        }
    };

    let plain: ImplItemFn = parse_quote! {
        fn door_exited(exit_point: DoorExit) -> Outcome<State> where Self: Sized {
            Handled
        }
    };

    let mut errors = None;

    check_generics(&generic, Role::ExitPointHandler, &mut errors);
    check_generics(&plain, Role::ExitPointHandler, &mut errors);

    let message = "exit point handlers can not define their generics themselves";

    assert_eq!(messages(errors), [message]);

    let (_, errors) = collect_nodes(
        &mut parse_quote! {
            impl Washer {
                #[submachine(machine = door::Door, field = door, exit_point_handler = door_exited)]
                fn loading() -> Outcome<State> {
                    Super
                }

                #[exit_point_handler]
                fn door_exited<'a>(exit_point: DoorExit) -> Outcome<State> {
                    Handled
                }
            }
        },
        &names(),
    );

    assert_eq!(messages(errors), [message]);
}

#[test]
fn default_on_non_state_input_is_reported() {
    let state: ImplItemFn = parse_quote! {
        fn on(#[default] event: &Event, #[default] counter: &mut u32) -> Outcome<State> {
            Handled
        }
    };

    let superstate: ImplItemFn = parse_quote! {
        fn group(#[default] counter: &u32) -> Outcome<State> {
            Super
        }
    };

    let mut errors = None;

    check_default_attributes(&state, Role::State, &names(), &mut errors);
    check_default_attributes(&superstate, Role::Superstate, &names(), &mut errors);

    assert_eq!(
        messages(errors),
        [
            "`#[default]` is only supported on state inputs",
            "`#[default]` is only supported on state inputs",
        ]
    );
}

#[test]
fn non_identifier_pattern_is_reported() {
    let state: ImplItemFn = parse_quote! {
        fn on((a, b): &(u8, u8), _: &u8, counter: &u32) -> Outcome<State> {
            Handled
        }
    };

    let mut errors = None;

    check_input_patterns(&state, &mut errors);

    assert_eq!(
        messages(errors),
        [
            "tuple pattern is not supported",
            "wildcard pattern is not supported"
        ]
    );
}

#[test]
fn input_by_value_is_reported() {
    let state: ImplItemFn = parse_quote! {
        fn on(&mut self, counter: u32, event: &Event, total: &u32) -> Outcome<State> {
            Handled
        }
    };

    let mut errors = None;

    check_inputs_by_reference(&state, Role::State, &names(), &mut errors);

    assert_eq!(messages(errors), ["input must be passed as a reference"]);
}

#[test]
fn superstate_inputs_become_borrowed_fields() {
    let model = model(parse_quote! {
        impl Counter {
            #[superstate]
            fn blinking(counter: &mut u32, event: &Event) -> Outcome<State> {
                Super
            }
        }
    });

    let [field] = model.superstates[0].fields.as_slice() else {
        panic!("the superstate should have one field");
    };

    let field_type = &field.ty;

    assert_eq!(field.name, ident("counter"));
    assert_eq!(quote!(#field_type).to_string(), "& 'sub mut u32");
}

#[test]
fn superstate_links_are_resolved() {
    let model = model(parse_quote! {
        impl Counter {
            #[state(superstate = blinking)]
            fn on(event: &Event) -> Outcome<State> {
                Super
            }

            #[superstate]
            fn blinking(event: &Event) -> Outcome<State> {
                Super
            }
        }
    });

    assert_eq!(model.states[0].superstate, Some(ident("blinking")));
}

#[test]
fn unknown_superstate_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Counter {
            #[state(superstate = missing)]
            fn on(event: &Event) -> Outcome<State> {
                Super
            }

            #[superstate]
            fn blinking(event: &Event) -> Outcome<State> {
                Super
            }
        }
    };

    let message = match analyze(arguments(), item) {
        Ok(_) => panic!("an unknown superstate should be rejected"),
        Err(error) => error.to_string(),
    };

    assert!(
        message.starts_with("superstate not found"),
        "unexpected message: {message}"
    );
}

#[test]
fn superstate_cycle_is_reported() {
    let nodes = nodes(parse_quote! {
        impl Lamp {
            #[superstate(superstate = a)]
            fn c() -> Outcome<State> {
                Super
            }

            #[superstate(superstate = b)]
            fn a() -> Outcome<State> {
                Super
            }

            #[superstate(superstate = a)]
            fn b() -> Outcome<State> {
                Super
            }
        }
    });

    let mut errors = None;

    check_superstate_cycles(&nodes.superstates, &nodes.mounts, &mut errors);

    assert_eq!(messages(errors), ["superstate cycle detected: a -> b -> a"]);
}

#[test]
fn missing_superstate_field_is_reported() {
    let nodes = nodes(parse_quote! {
        impl Counter {
            #[state(superstate = group)]
            fn a(counter: &mut u32) -> Outcome<State> {
                Super
            }

            #[state(superstate = inner)]
            fn b() -> Outcome<State> {
                Super
            }

            #[superstate(superstate = group)]
            fn inner() -> Outcome<State> {
                Super
            }

            #[superstate]
            fn group(counter: &u32) -> Outcome<State> {
                Super
            }
        }
    });

    let mut errors = None;

    check_superstate_fields(&nodes.states, &nodes.superstates, &mut errors);

    assert_eq!(
        messages(errors),
        ["state `b` lacks field `counter` required by superstate `group`"]
    );
}

#[test]
fn mount_is_modeled() {
    let model = model(parse_quote! {
        impl House {
            /// Loads the door.
            #[submachine(machine = door::Door, field = door, name = Loading, superstate = group)]
            fn load(&mut self, event: &Event) -> Outcome<State> {
                Super
            }

            #[superstate]
            fn group() -> Outcome<State> {
                Super
            }
        }
    });

    let [mount] = model.mounts.as_slice() else {
        panic!("the machine should have one mount");
    };

    let machine = &mount.machine;

    assert_eq!(mount.handler, ident("load"));
    assert_eq!(mount.variant, ident("Loading"));
    assert_eq!(mount.constructor, ident("loading"));
    assert_eq!(quote!(#machine).to_string(), "door :: Door");
    assert_eq!(mount.field, ident("door"));
    assert_eq!(mount.superstate, Some(ident("group")));
    assert_eq!(mount.inputs, [InputKind::Receiver, InputKind::Event]);
    assert_eq!(mount.docs.len(), 1);

    let ImplItem::Fn(function) = &model.item.items[0] else {
        panic!("the mount handler should stay a function");
    };

    assert!(
        !function
            .attrs
            .iter()
            .any(|attribute| attribute.path().is_ident("submachine"))
    );

    let (_, errors) = collect_nodes(
        &mut parse_quote! {
            impl House {
                #[submachine(field = door)]
                fn untyped() -> Outcome<State> {
                    Super
                }

                #[submachine(machine = door::Door)]
                fn unstored() -> Outcome<State> {
                    Super
                }
            }
        },
        &names(),
    );

    assert_eq!(
        messages(errors),
        [
            "missing `machine = …`; name the submachine's type",
            "missing `field = …`; name the field holding the submachine's storage",
        ]
    );
}

#[test]
fn submachine_input_is_classified() {
    let model = model(parse_quote! {
        impl House {
            #[submachine(machine = door::Door, field = door)]
            fn loading(submachine: &mut door::Door, event: &Event) -> Outcome<State> {
                Super
            }
        }
    });

    assert_eq!(
        model.mounts[0].inputs,
        [InputKind::Submachine, InputKind::Event]
    );

    let mut state: ImplItemFn = parse_quote! {
        fn on(submachine: &mut u8) -> Outcome<State> {
            Handled
        }
    };

    let mut errors = None;
    let inputs = handler_inputs(&mut state, Role::State, &names(), &mut None, &mut errors);

    assert!(errors.is_none());
    assert!(matches!(
        inputs.as_slice(),
        [InputKind::LocalStorage { name, .. }] if *name == "submachine"
    ));
}

#[test]
fn mount_handler_local_storage_is_reported() {
    let storing: ImplItemFn = parse_quote! {
        fn loading(
            &mut self,
            submachine: &mut door::Door,
            count: &mut u32,
            event: &Event,
            context: &mut Sink,
            level: &u8,
        ) -> Outcome<State> {
            Super
        }
    };

    let plain: ImplItemFn = parse_quote! {
        fn loading(
            &mut self,
            submachine: &mut door::Door,
            event: &Event,
            context: &mut Sink,
        ) -> Outcome<State> {
            Super
        }
    };

    let mut accepted = None;

    check_mount_inputs(&plain, &names(), &mut accepted);

    assert!(accepted.is_none());

    let mut errors = None;

    check_mount_inputs(&storing, &names(), &mut errors);

    assert_eq!(
        messages(errors),
        [
            "submachine handlers can not take state-local storage",
            "submachine handlers can not take state-local storage",
        ]
    );
}

#[test]
fn submachine_input_outside_mount_is_reported() {
    let state: ImplItemFn = parse_quote! {
        fn on(event: &Event, submachine: &mut door::Door) -> Outcome<State> {
            Handled
        }
    };

    let superstate: ImplItemFn = parse_quote! {
        fn group(submachine: &door::Door) -> Outcome<State> {
            Super
        }
    };

    let action: ImplItemFn = parse_quote! {
        fn prepare(&mut self, submachine: &mut door::Door) {}
    };

    let mount: ImplItemFn = parse_quote! {
        fn loading(submachine: &mut door::Door, event: &Event) -> Outcome<State> {
            Super
        }
    };

    let mut accepted = None;

    check_submachine_input(&mount, Role::Submachine, &names(), &mut accepted);

    assert!(accepted.is_none());

    let mut errors = None;

    check_submachine_input(&state, Role::State, &names(), &mut errors);
    check_submachine_input(&superstate, Role::Superstate, &names(), &mut errors);
    check_submachine_input(&action, Role::Action, &names(), &mut errors);

    let message = "`submachine` is only available on submachine handlers, their actions and \
                   exit point handlers";

    assert_eq!(messages(errors), [message, message, message]);
}

#[test]
fn receiver_and_submachine_conflict_is_reported() {
    let (_, errors) = collect_nodes(
        &mut parse_quote! {
            impl House {
                #[submachine(machine = Door, field = door, entry_action = greet)]
                fn loading(&mut self, submachine: &mut Door) -> Outcome<State> {
                    Super
                }

                #[action]
                fn greet(&self, context: &mut Sink, submachine: &mut Door) {}

                #[action]
                fn unrelated(&mut self) {}
            }
        },
        &names(),
    );

    let message = "`submachine` borrows field `door` of `self`; take either a receiver or \
                   `submachine`, not both";

    assert_eq!(messages(errors), [message, message]);
}

#[test]
fn mount_action_may_take_submachine() {
    let model = model(parse_quote! {
        impl House {
            #[action]
            fn greet(submachine: &mut Door) {}

            #[submachine(machine = Door, field = door, entry_action = greet)]
            fn loading(event: &Event) -> Outcome<State> {
                Super
            }
        }
    });

    assert_eq!(model.actions[0].inputs, [InputKind::Submachine]);
    assert_eq!(model.mounts[0].entry_action, Some(ident("greet")));
    assert_eq!(model.submachine_identifier, ident("submachine"));

    let item: ItemImpl = parse_quote! {
        impl House {
            #[action]
            fn greet(submachine: &mut Door) {}

            #[submachine(machine = Door, field = door, entry_action = greet, exit_action = absent)]
            fn loading(event: &Event) -> Outcome<State> {
                Super
            }
        }
    };

    let message = match analyze(arguments(), item) {
        Ok(_) => panic!("an unknown mount exit action should be rejected"),
        Err(error) => error.to_string(),
    };

    assert_eq!(message, "exit action not found");
}

#[test]
fn exit_point_handler_inputs_are_classified() {
    let (nodes, errors) = collect_nodes(
        &mut parse_quote! {
            impl Washer {
                #[submachine(machine = door::Door, field = door, exit_point_handler = door_exited)]
                fn loading(event: &Event) -> Outcome<State> {
                    Super
                }

                #[exit_point_handler]
                fn door_exited(&mut self, exit_point: DoorExit, context: &mut ()) -> Outcome<State> {
                    Handled
                }

                #[state]
                fn idle(exit_point: &u8) -> Outcome<State> {
                    Handled
                }
            }
        },
        &names(),
    );

    let [exit_point_handler] = nodes.exit_point_handlers.as_slice() else {
        panic!("the machine should have one exit point handler");
    };

    assert_eq!(exit_point_handler.name, ident("door_exited"));
    assert_eq!(
        exit_point_handler.inputs,
        [
            InputKind::Receiver,
            InputKind::ExitPoint,
            InputKind::Context
        ]
    );
    assert!(nodes.states[0].inputs.is_empty());
    assert_eq!(
        messages(errors),
        ["`exit_point` is only available on exit point handlers"]
    );

    let arguments: MachineArgs =
        syn::parse_str("initial = State::idle(), exit_point_identifier = done").unwrap();

    let item: ItemImpl = parse_quote! {
        impl Washer {
            #[submachine(machine = door::Door, field = door, exit_point_handler = door_exited)]
            fn loading(event: &Event) -> Outcome<State> {
                Super
            }

            #[exit_point_handler]
            fn door_exited(done: DoorExit, exit_point: &u8) -> Outcome<State> {
                Handled
            }
        }
    };

    let model = match analyze(arguments, item) {
        Ok(model) => model,
        Err(error) => panic!("analysis failed: {error}"),
    };

    assert_eq!(model.exit_point_identifier, ident("done"));
    assert!(matches!(
        model.exit_point_handlers[0].inputs.as_slice(),
        [InputKind::ExitPoint, InputKind::LocalStorage { name, .. }] if *name == "exit_point"
    ));
}

#[test]
fn mount_references_exit_point_handler() {
    let model = model(parse_quote! {
        impl Washer {
            #[exit_point_handler]
            fn door_exited(submachine: &mut door::Door, exit_point: DoorExit) -> Outcome<State> {
                Handled
            }

            #[submachine(machine = door::Door, field = door, exit_point_handler = door_exited)]
            fn loading(event: &Event) -> Outcome<State> {
                Super
            }

            #[submachine(machine = door::Door, field = spare)]
            fn spare(event: &Event) -> Outcome<State> {
                Super
            }
        }
    });

    assert_eq!(
        model.mounts[0].exit_point_handler,
        Some(ident("door_exited"))
    );
    assert_eq!(model.mounts[1].exit_point_handler, None);
    assert_eq!(model.exit_point_handlers[0].name, ident("door_exited"));
    assert_eq!(
        model.exit_point_handlers[0].inputs,
        [InputKind::Submachine, InputKind::ExitPoint]
    );
    assert_eq!(model.exit_point_identifier, ident("exit_point"));

    let (_, errors) = collect_nodes(
        &mut parse_quote! {
            impl Washer {
                #[submachine(machine = door::Door, field = door, exit_point_handler = door_exited)]
                fn loading(event: &Event) -> Outcome<State> {
                    Super
                }

                #[exit_point_handler]
                fn door_exited(&mut self, submachine: &mut door::Door, exit_point: DoorExit)
                    -> Outcome<State>
                {
                    Handled
                }
            }
        },
        &names(),
    );

    assert_eq!(
        messages(errors),
        [
            "`submachine` borrows field `door` of `self`; take either a receiver or \
             `submachine`, not both"
        ]
    );
}

#[test]
fn missing_exit_point_handler_is_reported() {
    let nodes = nodes(parse_quote! {
        impl Washer {
            #[submachine(machine = door::Door, field = door, exit_point_handler = door_exited)]
            fn loading() -> Outcome<State> {
                Super
            }

            #[submachine(machine = door::Door, field = spare, exit_point_handler = greet)]
            fn spare() -> Outcome<State> {
                Super
            }

            #[submachine(machine = door::Door, field = back, exit_point_handler = absent)]
            fn back() -> Outcome<State> {
                Super
            }

            #[exit_point_handler]
            fn door_exited(exit_point: DoorExit) -> Outcome<State> {
                Handled
            }

            #[action]
            fn greet() {}
        }
    });

    let mut errors = None;

    check_exit_point_handler_references(&nodes.mounts, &nodes.exit_point_handlers, &mut errors);

    assert_eq!(
        messages(errors),
        [
            "exit point handler not found",
            "exit point handler not found"
        ]
    );
}

#[test]
fn unused_exit_point_handler_is_reported() {
    let shared = nodes(parse_quote! {
        impl Washer {
            #[submachine(machine = door::Door, field = door, exit_point_handler = door_exited)]
            fn loading() -> Outcome<State> {
                Super
            }

            #[submachine(machine = door::Door, field = spare, exit_point_handler = door_exited)]
            fn spare() -> Outcome<State> {
                Super
            }

            #[exit_point_handler]
            fn door_exited(exit_point: DoorExit) -> Outcome<State> {
                Handled
            }
        }
    });

    let mut accepted = None;

    check_unused_exit_point_handlers(&shared.mounts, &shared.exit_point_handlers, &mut accepted);

    assert!(accepted.is_none());

    let unused = nodes(parse_quote! {
        impl Washer {
            #[submachine(machine = door::Door, field = door, exit_point_handler = door_exited)]
            fn loading() -> Outcome<State> {
                Super
            }

            #[exit_point_handler]
            fn door_exited(exit_point: DoorExit) -> Outcome<State> {
                Handled
            }

            #[exit_point_handler]
            fn spare_exited(exit_point: DoorExit) -> Outcome<State> {
                Handled
            }
        }
    });

    let mut errors = None;

    check_unused_exit_point_handlers(&unused.mounts, &unused.exit_point_handlers, &mut errors);

    assert_eq!(messages(errors), ["unused exit point handler"]);
}

#[test]
fn exit_input_outside_exit_point_handler_is_reported() {
    let state: ImplItemFn = parse_quote! {
        fn on(event: &Event, exit_point: &u8) -> Outcome<State> {
            Handled
        }
    };

    let superstate: ImplItemFn = parse_quote! {
        fn group(exit_point: u8) -> Outcome<State> {
            Super
        }
    };

    let mount: ImplItemFn = parse_quote! {
        fn loading(submachine: &mut door::Door, exit_point: &mut u8) -> Outcome<State> {
            Super
        }
    };

    let action: ImplItemFn = parse_quote! {
        fn prepare(&mut self, exit_point: &u8) {}
    };

    let plain: ImplItemFn = parse_quote! {
        fn off(event: &Event, done: &u8) -> Outcome<State> {
            Handled
        }
    };

    let mut accepted = None;

    check_exit_input(&plain, &names(), &mut accepted);

    assert!(accepted.is_none());

    let mut errors = None;

    for function in [&state, &superstate, &mount, &action] {
        check_exit_input(function, &names(), &mut errors);
    }

    let message = "`exit_point` is only available on exit point handlers";

    assert_eq!(messages(errors), [message, message, message, message]);

    let renamed = InputNames {
        exit: ident("done"),
        ..names()
    };

    let mut renamed_errors = None;

    check_exit_input(&state, &renamed, &mut renamed_errors);
    check_exit_input(&plain, &renamed, &mut renamed_errors);

    assert_eq!(
        messages(renamed_errors),
        ["`done` is only available on exit point handlers"]
    );

    let (nodes, errors) = collect_nodes(
        &mut parse_quote! {
            impl Washer {
                #[submachine(machine = door::Door, field = door)]
                fn loading(exit_point: &u8) -> Outcome<State> {
                    Super
                }

                #[state]
                fn idle(exit_point: u8) -> Outcome<State> {
                    Handled
                }
            }
        },
        &names(),
    );

    assert!(nodes.mounts[0].inputs.is_empty());
    assert!(nodes.states[0].inputs.is_empty());
    assert_eq!(messages(errors), [message, message]);
}

#[test]
fn superstate_storage_over_mount_is_reported() {
    let nodes = nodes(parse_quote! {
        impl House {
            #[submachine(machine = door::Door, field = door, superstate = inner)]
            fn loading() -> Outcome<State> {
                Super
            }

            #[submachine(machine = door::Door, field = spare, superstate = loading)]
            fn nested() -> Outcome<State> {
                Super
            }

            #[superstate(superstate = outer)]
            fn inner() -> Outcome<State> {
                Super
            }

            #[superstate(superstate = stored)]
            fn outer(event: &Event) -> Outcome<State> {
                Super
            }

            #[superstate]
            fn stored(count: &u32) -> Outcome<State> {
                Super
            }

            #[state(superstate = unrelated)]
            fn on(count: &mut u32) -> Outcome<State> {
                Super
            }

            #[superstate(local_storage(count: u32))]
            fn unrelated() -> Outcome<State> {
                Super
            }
        }
    });

    let mut errors = None;

    check_superstate_storage(&nodes.superstates, &nodes.mounts, &mut errors);

    assert_eq!(
        messages(errors),
        ["superstate `stored` has local storage but contains submachine `loading`"]
    );
}

#[test]
fn mounts_take_part_in_superstate_links() {
    let model = model(parse_quote! {
        impl House {
            #[state(superstate = loading)]
            fn on() -> Outcome<State> {
                Super
            }

            #[submachine(machine = door::Door, field = door, superstate = group)]
            fn loading() -> Outcome<State> {
                Super
            }

            #[superstate]
            fn group() -> Outcome<State> {
                Super
            }
        }
    });

    assert_eq!(model.states[0].superstate, Some(ident("loading")));
    assert_eq!(model.mounts[0].superstate, Some(ident("group")));

    let nodes = nodes(parse_quote! {
        impl House {
            #[state(name = Loading)]
            fn waiting() -> Outcome<State> {
                Handled
            }

            #[submachine(machine = door::Door, field = door, superstate = group)]
            fn loading() -> Outcome<State> {
                Super
            }

            #[superstate(superstate = loading)]
            fn group() -> Outcome<State> {
                Super
            }

            #[submachine(machine = door::Door, field = spare, superstate = missing)]
            fn spare() -> Outcome<State> {
                Super
            }
        }
    });

    let mut errors = None;

    check_duplicate_variants(
        &nodes.states,
        &nodes.superstates,
        &nodes.mounts,
        &mut errors,
    );
    check_superstate_references(
        &nodes.states,
        &nodes.superstates,
        &nodes.mounts,
        &mut errors,
    );
    check_superstate_cycles(&nodes.superstates, &nodes.mounts, &mut errors);

    assert_eq!(
        messages(errors),
        [
            "duplicate variant `Loading`",
            "superstate not found",
            "superstate cycle detected: group -> loading -> group",
        ]
    );
}

#[test]
fn undeclared_context_is_reported_once() {
    let nodes = nodes(parse_quote! {
        impl Writer {
            #[state]
            fn on(context: &mut Sink) -> Outcome<State> {
                Handled
            }

            #[state]
            fn off(context: &mut Sink) -> Outcome<State> {
                Handled
            }
        }
    });

    let mut declared = None;

    check_context_declared(&nodes.context_inputs, true, &mut declared);

    assert!(declared.is_none());

    let mut undeclared = None;

    check_context_declared(&nodes.context_inputs, false, &mut undeclared);

    let Some(error) = undeclared else {
        panic!("an undeclared context type should be reported");
    };

    assert_eq!(error.clone().into_iter().count(), 1);
    assert_eq!(
        error.to_string(),
        "context type must be declared with `context = Type` on `#[state_machine]`"
    );
}

#[test]
fn custom_with_derive_is_reported() {
    let combined: MachineArgs =
        syn::parse_str("initial = State::a(), state(custom, derive(Debug))").unwrap();
    let alone: MachineArgs = syn::parse_str("initial = State::a(), state(custom)").unwrap();

    let mut errors = None;

    check_custom_with_derives(&combined.state, &mut errors);
    check_custom_with_derives(&alone.state, &mut errors);

    assert_eq!(messages(errors), ["can not use `custom` with derives"]);
}

#[test]
fn conflicting_event_types_are_reported() {
    let mut event_type = None;
    let mut errors = None;

    check_event_type(&mut event_type, &parse_quote!(Event), &mut errors);
    check_event_type(&mut event_type, &parse_quote!(Event), &mut errors);
    check_event_type(&mut event_type, &parse_quote!(Other), &mut errors);

    let Some(recorded) = event_type else {
        panic!("the first event type should be recorded");
    };

    assert_eq!(quote!(#recorded).to_string(), "Event");
    assert_eq!(messages(errors), ["conflicting event types"]);
}

#[test]
fn independent_errors_are_combined() {
    let nodes = nodes(parse_quote! {
        impl Door {
            #[state(superstate = missing, entry_action = absent)]
            fn waiting() -> Outcome<State> {
                Handled
            }
        }
    });

    let mut errors = None;

    check_links(
        &nodes.states,
        &nodes.superstates,
        &nodes.mounts,
        &nodes.actions,
        &mut errors,
    );

    let Some(error) = errors else {
        panic!("the unknown superstate and entry action should be reported");
    };

    assert_eq!(error.clone().into_iter().count(), 2);
    assert_eq!(
        messages(Some(error)),
        ["entry action not found", "superstate not found"]
    );
}

#[test]
fn async_handler_makes_machine_awaitable() {
    let model = model(parse_quote! {
        impl Blinky {
            #[state(entry_action = light)]
            async fn on(event: &Event) -> Outcome<State> {
                Handled
            }

            #[action]
            fn light(&mut self) {}
        }
    });

    assert_eq!(model.mode, Mode::Awaitable);
    assert!(model.states[0].is_async);
    assert!(!model.actions[0].is_async);
}

#[test]
fn async_hook_in_impl_makes_machine_awaitable() {
    let item: ItemImpl = parse_quote! {
        impl Blinky {
            fn before(&mut self, node: StateOrSuperstate<'_, State, ()>, event: &Event) {}

            async fn after(&mut self, node: StateOrSuperstate<'_, State, ()>, event: &Event) {}

            #[state]
            fn on(event: &Event) -> Outcome<State> {
                Handled
            }
        }
    };

    let qualified: MachineArgs = syn::parse_str(
        "initial = State::on(), before_dispatch = Self::before, after_dispatch = Self::after",
    )
    .unwrap();

    let bare: MachineArgs =
        syn::parse_str("initial = State::on(), after_dispatch = after").unwrap();

    for arguments in [qualified, bare] {
        let model = match analyze(arguments, item.clone()) {
            Ok(model) => model,
            Err(error) => panic!("analysis failed: {error}"),
        };

        assert_eq!(model.mode, Mode::Awaitable);
    }
}

#[test]
fn plain_machine_stays_blocking() {
    let arguments: MachineArgs = syn::parse_str(
        "initial = State::on(), before_dispatch = Self::before, \
         after_transition = hooks::elsewhere",
    )
    .unwrap();

    let item: ItemImpl = parse_quote! {
        impl Blinky {
            fn before(&mut self, node: StateOrSuperstate<'_, State, ()>, event: &Event) {}

            async fn elsewhere(&mut self) {}

            #[state(entry_action = light)]
            fn on(event: &Event) -> Outcome<State> {
                Handled
            }

            #[action]
            fn light(&mut self) {}
        }
    };

    let model = match analyze(arguments, item) {
        Ok(model) => model,
        Err(error) => panic!("analysis failed: {error}"),
    };

    assert_eq!(model.mode, Mode::Blocking);
}

fn effect_arguments() -> MachineArgs {
    syn::parse_str("initial = State::on(), effect = Log").unwrap()
}

fn analysis_messages(arguments: MachineArgs, item: ItemImpl) -> Vec<String> {
    messages(analyze(arguments, item).err())
}

#[test]
fn effect_handler_inputs_are_classified() {
    let arguments: MachineArgs = syn::parse_str(
        "initial = State::on(), context = Sink<'ctx, 'data>, effect = Log, \
         effect_identifier = change",
    )
    .unwrap();

    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[effect_handler]
            fn apply(&mut self, change: &Log, context: &mut Sink<'_, '_>) {}
        }
    };

    let model = match analyze(arguments, item) {
        Ok(model) => model,
        Err(error) => panic!("analysis failed: {error}"),
    };

    assert_eq!(model.effect_type, Some(parse_quote!(Log)));
    assert_eq!(model.mode, Mode::Blocking);

    let Some(effect_handler) = model.effect_handler else {
        panic!("the machine should have an effect handler");
    };

    assert_eq!(effect_handler.name, ident("apply"));
    assert_eq!(
        effect_handler.inputs,
        [InputKind::Receiver, InputKind::Effect, InputKind::Context]
    );
    assert!(!effect_handler.is_async);
}

#[test]
fn async_effect_handler_makes_machine_awaitable() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[effect_handler]
            async fn apply(effect: &Log) {}
        }
    };

    let model = match analyze(effect_arguments(), item) {
        Ok(model) => model,
        Err(error) => panic!("analysis failed: {error}"),
    };

    assert_eq!(model.mode, Mode::Awaitable);
    assert!(
        model
            .effect_handler
            .is_some_and(|effect_handler| effect_handler.is_async)
    );
}

#[test]
fn missing_effect_handler_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }
        }
    };

    assert_eq!(
        analysis_messages(effect_arguments(), item.clone()),
        ["missing effect handler; add an `#[effect_handler]` for effect type `Log`"]
    );

    let qualified: MachineArgs =
        syn::parse_str("initial = State::on(), effect = door::Log<(u8, &'static str)>").unwrap();

    assert_eq!(
        analysis_messages(qualified, item),
        [
            "missing effect handler; add an `#[effect_handler]` for effect type \
             `door::Log<(u8, &'static str)>`"
        ]
    );
}

#[test]
fn effect_handler_without_effect_type_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[effect_handler]
            fn apply(effect: &Log) {}
        }
    };

    assert_eq!(
        analysis_messages(arguments(), item),
        ["effect handler without an effect type; declare `effect = ...` on `#[state_machine]`"]
    );
}

#[test]
fn duplicate_effect_handler_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[effect_handler]
            fn apply(effect: &Log) {}

            #[effect_handler]
            fn repeat(effect: &Log) {}
        }
    };

    assert_eq!(
        analysis_messages(effect_arguments(), item),
        ["duplicate effect handler"]
    );
}

#[test]
fn effect_handler_inputs_are_restricted() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[effect_handler]
            fn apply(
                event: &Event,
                submachine: &mut door::Door,
                exit_point: DoorExit,
                count: &mut u32,
            ) {
            }
        }
    };

    let message = "effect handlers take only a receiver, `effect` and `context`";

    assert_eq!(analysis_messages(effect_arguments(), item), [message; 4]);

    let malformed: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[effect_handler]
            fn apply(#[default] effect: Log, (first, second): &Pair) {}
        }
    };

    assert_eq!(
        analysis_messages(effect_arguments(), malformed),
        [
            "`#[default]` is only supported on state inputs",
            "tuple pattern is not supported",
            "input must be passed as a reference",
        ]
    );
}

#[test]
fn effect_handler_generics_are_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[effect_handler]
            fn apply<T>(effect: &Log) {}
        }
    };

    assert_eq!(
        analysis_messages(effect_arguments(), item),
        ["effect handlers can not define their generics themselves"]
    );
}

#[test]
fn effect_handler_on_non_function_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[effect_handler]
            const LIMIT: u32 = 1;
        }
    };

    assert_eq!(
        analysis_messages(arguments(), item),
        ["`#[effect_handler]` can only be applied to functions"]
    );
}

fn entry_point_arguments() -> MachineArgs {
    syn::parse_str("initial = State::on(), entry_point = Entry").unwrap()
}

#[test]
fn entry_point_handler_input_is_classified() {
    let arguments: MachineArgs =
        syn::parse_str("initial = State::on(), entry_point = Entry, entry_point_identifier = gate")
            .unwrap();

    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[entry_point_handler]
            fn enter(gate: Entry) -> (StateTarget<Self>, ()) {
                (State::on().into(), ())
            }
        }
    };

    let model = match analyze(arguments, item) {
        Ok(model) => model,
        Err(error) => panic!("analysis failed: {error}"),
    };

    assert_eq!(model.entry_point_type, Some(parse_quote!(Entry)));

    let Some(handler) = model.entry_point_handler else {
        panic!("the machine should have an entry point handler");
    };

    assert_eq!(handler.name, ident("enter"));
    assert_eq!(handler.inputs, [InputKind::EntryPoint]);
}

#[test]
fn missing_entry_point_handler_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }
        }
    };

    assert_eq!(
        analysis_messages(entry_point_arguments(), item),
        [
            "missing entry point handler; add an `#[entry_point_handler]` for entry point \
             type `Entry`"
        ]
    );
}

#[test]
fn entry_point_handler_without_entry_point_type_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[entry_point_handler]
            fn enter(entry_point: Entry) {}
        }
    };

    assert_eq!(
        analysis_messages(arguments(), item),
        [
            "entry point handler without an entry point type; declare `entry_point = ...` \
             on `#[state_machine]`"
        ]
    );
}

#[test]
fn duplicate_entry_point_handler_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[entry_point_handler]
            fn enter(entry_point: Entry) {}

            #[entry_point_handler]
            fn again(entry_point: Entry) {}
        }
    };

    assert_eq!(
        analysis_messages(entry_point_arguments(), item),
        ["duplicate entry point handler"]
    );
}

#[test]
fn entry_point_handler_on_non_function_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[entry_point_handler]
            const LIMIT: u32 = 1;
        }
    };

    assert_eq!(
        analysis_messages(arguments(), item),
        ["`#[entry_point_handler]` can only be applied to functions"]
    );
}

#[test]
fn entry_point_handler_inputs_are_restricted() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[entry_point_handler]
            fn enter(
                &self,
                event: &Event,
                context: &mut u32,
                entry_point: Entry,
                count: &mut u32,
            ) {
            }
        }
    };

    let message =
        "entry point handlers take only `entry_point`; they run before the instance exists";

    assert_eq!(
        analysis_messages(entry_point_arguments(), item),
        [message; 4]
    );
}

#[test]
fn async_entry_point_handler_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[entry_point_handler]
            async fn enter(entry_point: Entry) {}
        }
    };

    assert_eq!(
        analysis_messages(entry_point_arguments(), item),
        ["entry point handlers can not be `async`"]
    );
}

#[test]
fn entry_point_handler_generics_are_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[entry_point_handler]
            fn enter<T>(entry_point: Entry) {}
        }
    };

    assert_eq!(
        analysis_messages(entry_point_arguments(), item),
        ["entry point handlers can not define their generics themselves"]
    );
}

#[test]
fn initial_key_naming_an_initial_function_resolves_to_it() {
    let model = analyze(
        syn::parse_str("initial = start").unwrap(),
        parse_quote! {
            impl Lamp {
                #[state]
                fn on() -> Outcome<State> {
                    Handled
                }

                #[initial]
                fn start() -> (StateTarget<Self>, ()) {
                    (State::on().into(), ())
                }
            }
        },
    )
    .unwrap_or_else(|error| panic!("analysis failed: {error}"));

    assert_eq!(model.initial, InitialSource::Function(ident("start")));
}

#[test]
fn initial_key_with_other_expression_is_the_shorthand() {
    // `start` is a plain function here, and the paths share their last
    // segment with the initial function `on`.
    for value in ["State::on()", "start", "State::on", "Self::on"] {
        let model = analyze(
            syn::parse_str(&format!("initial = {value}")).unwrap(),
            parse_quote! {
                impl Lamp {
                    #[state]
                    fn off() -> Outcome<State> {
                        Handled
                    }

                    fn start() {}

                    #[superstate(initial = on)]
                    fn powered() -> Outcome<State> {
                        Super
                    }

                    #[initial]
                    fn on() -> (StateTarget<Self>, ()) {
                        (State::off().into(), ())
                    }
                }
            },
        )
        .unwrap_or_else(|error| panic!("analysis failed: {error}"));

        let expression: Expr = syn::parse_str(value).unwrap();

        assert_eq!(model.initial, InitialSource::Expression(expression));
    }
}

#[test]
fn initial_functions_not_used_exactly_once_are_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[superstate(initial = shared)]
            fn first() -> Outcome<State> {
                Super
            }

            #[superstate(initial = shared)]
            fn second() -> Outcome<State> {
                Super
            }

            #[superstate(initial = shared)]
            fn third() -> Outcome<State> {
                Super
            }

            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[initial]
            fn shared() -> (StateTarget<Self>, ()) {
                (State::on().into(), ())
            }

            #[initial]
            fn forgotten() -> (StateTarget<Self>, ()) {
                (State::on().into(), ())
            }
        }
    };

    assert_eq!(
        analysis_messages(syn::parse_str("initial = shared").unwrap(), item),
        [
            "initial function `shared` is used by more than one composite",
            "unused initial function; name it with `initial = ...` on its composite",
        ]
    );
}

#[test]
fn invalid_initial_functions_are_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[superstate(initial = with_input)]
            fn first() -> Outcome<State> {
                Super
            }

            #[superstate(initial = later)]
            fn second() -> Outcome<State> {
                Super
            }

            #[superstate(initial = generic)]
            fn third() -> Outcome<State> {
                Super
            }

            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[initial]
            fn with_input(context: &mut u32) -> (StateTarget<Self>, ()) {
                (State::on().into(), ())
            }

            #[initial]
            async fn later() -> (StateTarget<Self>, ()) {
                (State::on().into(), ())
            }

            #[initial]
            fn generic<T>() -> (StateTarget<Self>, ()) {
                (State::on().into(), ())
            }
        }
    };

    assert_eq!(
        analysis_messages(arguments(), item),
        [
            "initial functions can not define their generics themselves",
            "initial functions take no inputs; an initial transition has no trigger and no \
             guard",
            "initial functions can not be `async`",
        ]
    );
}

#[test]
fn initial_on_non_function_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Lamp {
            #[state]
            fn on() -> Outcome<State> {
                Handled
            }

            #[initial]
            const LIMIT: u32 = 1;
        }
    };

    assert_eq!(
        analysis_messages(arguments(), item),
        ["`#[initial]` can only be applied to functions"]
    );
}

#[test]
fn sotu_attributes_are_removed_from_item() {
    let model = model(parse_quote! {
        impl Switch {
            /// Documented.
            #[inline]
            #[state]
            fn on(&mut self) -> Outcome<State> {
                Handled
            }
        }
    });

    let ImplItem::Fn(function) = &model.item.items[0] else {
        panic!("the handler should stay a function");
    };

    let is_state = |attribute: &Attribute| {
        attribute
            .path()
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "state")
    };

    assert!(!function.attrs.iter().any(is_state));
    assert!(
        function
            .attrs
            .iter()
            .any(|attribute| attribute.path().is_ident("inline"))
    );
    assert!(
        function
            .attrs
            .iter()
            .any(|attribute| attribute.path().is_ident("doc"))
    );
}

#[test]
fn final_state_with_inputs_is_reported() {
    let mut item: ItemImpl = parse_quote! {
        impl Washer {
            #[final_state]
            fn washed(&self) {}

            #[final_state]
            fn dried(event: &Event) {}
        }
    };

    let (_, errors) = collect_nodes(&mut item, &names());

    assert_eq!(
        messages(errors),
        ["final states take no inputs", "final states take no inputs"]
    );
}

#[test]
fn final_state_with_behavior_is_reported() {
    let mut item: ItemImpl = parse_quote! {
        impl Washer {
            #[final_state]
            fn washed() -> u8 {
                0
            }

            #[final_state]
            fn dried() {
                let _ = 1;
            }
        }
    };

    let (_, errors) = collect_nodes(&mut item, &names());

    assert_eq!(
        messages(errors),
        [
            "final states have no behavior; write `fn name() {}`",
            "final states have no behavior; write `fn name() {}`",
        ]
    );
}

#[test]
fn final_state_in_a_mount_is_reported() {
    let nodes = nodes(parse_quote! {
        impl Washer {
            #[submachine(machine = door::Door, field = door)]
            fn loading() -> Outcome<Self> {
                Super
            }

            #[final_state(superstate = loading)]
            fn done() {}
        }
    });

    let mut errors = None;

    check_superstate_references(
        &nodes.states,
        &nodes.superstates,
        &nodes.mounts,
        &mut errors,
    );
    check_final_state_parents(&nodes.states, &nodes.mounts, &mut errors);

    assert_eq!(
        messages(errors),
        ["final states belong to a superstate of the same machine"]
    );
}

#[test]
fn missing_completion_function_is_reported() {
    let item: ItemImpl = parse_quote! {
        impl Washer {
            #[state(completion = settle)]
            fn on() -> Outcome<Self> {
                Handled
            }

            #[state(completion = absent)]
            fn rinsing() -> Outcome<Self> {
                Super
            }

            #[superstate(completion = gone)]
            fn washing() -> Outcome<Self> {
                Super
            }

            #[completion]
            fn settle() -> Outcome<Self> {
                Handled
            }
        }
    };

    assert_eq!(
        analysis_messages(arguments(), item),
        [
            "completion function not found",
            "completion function not found"
        ]
    );
}

#[test]
fn unused_completion_function_is_reported() {
    let shared: ItemImpl = parse_quote! {
        impl Washer {
            #[state(completion = settle)]
            fn on() -> Outcome<Self> {
                Handled
            }

            #[state(completion = settle, superstate = washing)]
            fn parked() -> Outcome<Self> {
                Handled
            }

            #[superstate(completion = washing_done)]
            fn washing() -> Outcome<Self> {
                Super
            }

            #[completion]
            fn settle() -> Outcome<Self> {
                Handled
            }

            #[completion]
            fn washing_done() -> Outcome<Self> {
                Handled
            }
        }
    };

    assert!(analyze(arguments(), shared).is_ok());

    let unused: ItemImpl = parse_quote! {
        impl Washer {
            #[state]
            fn on() -> Outcome<Self> {
                Handled
            }

            #[completion]
            fn spare() -> Outcome<Self> {
                Handled
            }
        }
    };

    assert_eq!(
        analysis_messages(arguments(), unused),
        ["unused completion function"]
    );
}

#[test]
fn completion_function_with_event_is_reported() {
    let mut item: ItemImpl = parse_quote! {
        impl Washer {
            #[completion]
            fn rinsed(event: &Event) -> Outcome<Self> {
                Handled
            }

            #[completion]
            fn unloaded(exit_point: DoorExit) -> Outcome<Self> {
                Handled
            }
        }
    };

    let (nodes, errors) = collect_nodes(&mut item, &names());

    assert_eq!(
        messages(errors),
        [
            "completion functions take no event",
            "completion functions take no event"
        ]
    );
    assert!(
        nodes
            .completion_functions
            .iter()
            .all(|completion_function| completion_function.inputs.is_empty())
    );
}

#[test]
fn completion_function_generics_are_reported() {
    let mut item: ItemImpl = parse_quote! {
        impl Washer {
            #[completion]
            fn rinsed<T>() -> Outcome<Self> {
                Handled
            }

            #[completion]
            fn unloaded() -> Outcome<Self> where Self: Sized {
                Handled
            }
        }
    };

    let (_, errors) = collect_nodes(&mut item, &names());

    assert_eq!(
        messages(errors),
        ["completion functions can not define their generics themselves"]
    );
}

#[test]
fn completion_function_with_submachine_is_reported() {
    let mut item: ItemImpl = parse_quote! {
        impl Washer {
            #[completion]
            fn rinsed(submachine: &mut door::Door) -> Outcome<Self> {
                Handled
            }
        }
    };

    let (_, errors) = collect_nodes(&mut item, &names());

    assert_eq!(
        messages(errors),
        [
            "`submachine` is only available on submachine handlers, their actions and exit \
             point handlers"
        ]
    );
}
