use quote::quote;
use syn::parse_quote;

use super::*;

fn argument_error(source: &str) -> String {
    match syn::parse_str::<MachineArgs>(source) {
        Ok(_) => panic!("`{source}` should be rejected"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn machine_arguments_read_initial() {
    let arguments: MachineArgs = syn::parse_str("initial = State::idle()").unwrap();
    let initial = arguments.initial.unwrap();

    assert_eq!(quote!(#initial).to_string(), "State :: idle ()");
}

#[test]
fn machine_arguments_read_context_and_identifiers() {
    let arguments: MachineArgs = syn::parse_str(
        "initial = State::a(), context = Sink<'ctx, 'data>, event_identifier = input, \
         context_identifier = sink",
    )
    .unwrap();

    let initial = arguments.initial.unwrap();
    let context = arguments.context.unwrap();

    assert_eq!(quote!(#initial).to_string(), "State :: a ()");
    assert_eq!(quote!(#context).to_string(), "Sink < 'ctx , 'data >");
    assert!(
        arguments
            .event_identifier
            .is_some_and(|name| name == "input")
    );
    assert!(
        arguments
            .context_identifier
            .is_some_and(|name| name == "sink")
    );
}

#[test]
fn machine_arguments_read_exit_and_hooks() {
    let arguments: MachineArgs = syn::parse_str(
        "initial = State::a(), exit_point = Done, before_dispatch = Self::before, \
         after_dispatch = Self::after, before_transition = Self::leaving, \
         after_transition = Self::arrived",
    )
    .unwrap();

    let exit = arguments.exit_point.unwrap();
    let before_dispatch = arguments.before_dispatch.unwrap();
    let after_dispatch = arguments.after_dispatch.unwrap();
    let before_transition = arguments.before_transition.unwrap();
    let after_transition = arguments.after_transition.unwrap();

    assert_eq!(quote!(#exit).to_string(), "Done");
    assert_eq!(quote!(#before_dispatch).to_string(), "Self :: before");
    assert_eq!(quote!(#after_dispatch).to_string(), "Self :: after");
    assert_eq!(quote!(#before_transition).to_string(), "Self :: leaving");
    assert_eq!(quote!(#after_transition).to_string(), "Self :: arrived");
}

#[test]
fn machine_arguments_read_type_options() {
    let arguments: MachineArgs = syn::parse_str(
        "initial = MyState::a(), visibility = pub(crate), \
         state(name = MyState, derive(Debug, PartialEq)), \
         superstate(name = MySuperstate, derive(Debug))",
    )
    .unwrap();

    let visibility = arguments.visibility.unwrap();
    let paths = |derives: &[Path]| -> Vec<String> {
        derives
            .iter()
            .map(|path| quote!(#path).to_string())
            .collect()
    };

    assert_eq!(quote!(#visibility).to_string(), "pub (crate)");
    assert!(arguments.state.name.is_some_and(|name| name == "MyState"));
    assert!(arguments.state.custom.is_none());
    assert_eq!(paths(&arguments.state.derives), ["Debug", "PartialEq"]);
    assert!(
        arguments
            .superstate
            .name
            .is_some_and(|name| name == "MySuperstate")
    );
    assert_eq!(paths(&arguments.superstate.derives), ["Debug"]);

    let custom: MachineArgs =
        syn::parse_str("initial = Mine::Off {}, state(custom, name = Mine)").unwrap();

    assert!(custom.state.custom.is_some_and(|key| key == "custom"));
    assert!(custom.state.name.is_some_and(|name| name == "Mine"));
    assert!(custom.state.derives.is_empty());
}

#[test]
fn machine_arguments_read_awaitable_flag() {
    let trailing: MachineArgs = syn::parse_str("initial = State::a(), awaitable").unwrap();
    let leading: MachineArgs = syn::parse_str("awaitable, initial = State::a()").unwrap();
    let absent: MachineArgs = syn::parse_str("initial = State::a()").unwrap();
    let initial = leading.initial.unwrap();

    assert!(trailing.awaitable);
    assert!(leading.awaitable);
    assert_eq!(quote!(#initial).to_string(), "State :: a ()");
    assert!(!absent.awaitable);
    assert_eq!(
        argument_error("initial = State::a(), awaitable, awaitable"),
        "duplicate `awaitable` item"
    );
}

#[test]
fn unknown_argument_is_rejected() {
    let message = argument_error("initial = State::a(), bogus = 1");

    assert!(
        message.starts_with("unknown argument `bogus`"),
        "unexpected message: {message}"
    );
}

#[test]
fn duplicate_argument_is_rejected() {
    let message = argument_error("initial = State::a(), initial = State::b()");

    assert_eq!(message, "duplicate `initial` item");
}

#[test]
fn string_literal_argument_is_rejected() {
    let message = argument_error(r#"initial = "State::a()""#);

    assert!(
        message.starts_with("expected tokens, found string literal"),
        "unexpected message: {message}"
    );
    assert!(
        message.contains("`State::a()`"),
        "unexpected message: {message}"
    );
}

#[test]
fn state_attribute_accepts_no_arguments() {
    let bare: Attribute = parse_quote!(#[state]);
    let empty: Attribute = parse_quote!(#[state()]);

    assert!(matches!(
        parse_item_attribute(&bare),
        Ok(Some(ItemAttribute::State(_)))
    ));
    assert!(matches!(
        parse_item_attribute(&empty),
        Ok(Some(ItemAttribute::State(_)))
    ));
}

#[test]
fn state_arguments_read_every_key() {
    let attribute: Attribute = parse_quote! {
        #[state(
            name = Lit,
            entry_action = enter,
            exit_action = leave,
            local_storage(started: bool, count: u8)
        )]
    };

    let Ok(Some(ItemAttribute::State(arguments))) = parse_item_attribute(&attribute) else {
        panic!("the attribute should parse as a state");
    };

    let fields: Vec<String> = arguments
        .local_storage
        .iter()
        .map(|(name, ty)| quote!(#name: #ty).to_string())
        .collect();

    assert!(arguments.name.is_some_and(|name| name == "Lit"));
    assert!(arguments.entry_action.is_some_and(|name| name == "enter"));
    assert!(arguments.exit_action.is_some_and(|name| name == "leave"));
    assert_eq!(fields, ["started : bool", "count : u8"]);
}

#[test]
fn superstate_arguments_read_every_key() {
    let attribute: Attribute = parse_quote! {
        #[superstate(
            name = Lit,
            superstate = outer,
            entry_action = enter,
            exit_action = leave,
            initial = State::on(0),
            local_storage(started: &'sub mut bool, count: &'sub u8)
        )]
    };

    let Ok(Some(ItemAttribute::Superstate(arguments))) = parse_item_attribute(&attribute) else {
        panic!("the attribute should parse as a superstate");
    };

    let initial = arguments.initial;

    let fields: Vec<String> = arguments
        .local_storage
        .iter()
        .map(|(name, ty)| quote!(#name: #ty).to_string())
        .collect();

    assert!(arguments.name.is_some_and(|name| name == "Lit"));
    assert!(arguments.superstate.is_some_and(|name| name == "outer"));
    assert!(arguments.entry_action.is_some_and(|name| name == "enter"));
    assert!(arguments.exit_action.is_some_and(|name| name == "leave"));
    assert_eq!(quote!(#initial).to_string(), "State :: on (0)");
    assert_eq!(fields, ["started : & 'sub mut bool", "count : & 'sub u8"]);
}

#[test]
fn submachine_arguments_read_every_key() {
    let attribute: Attribute = parse_quote! {
        #[submachine(machine = door::Door, field = door, name = Loading, superstate = group)]
    };

    let Ok(Some(ItemAttribute::Submachine(arguments))) = parse_item_attribute(&attribute) else {
        panic!("the attribute should parse as a submachine");
    };

    let machine = arguments.machine;

    assert_eq!(quote!(#machine).to_string(), "door :: Door");
    assert!(arguments.field.is_some_and(|name| name == "door"));
    assert!(arguments.name.is_some_and(|name| name == "Loading"));
    assert!(arguments.superstate.is_some_and(|name| name == "group"));
}

#[test]
fn submachine_arguments_read_factory() {
    let attribute: Attribute = parse_quote! {
        #[submachine(machine = door::Door, field = door, factory = Self::make_door)]
    };

    let Ok(Some(ItemAttribute::Submachine(arguments))) = parse_item_attribute(&attribute) else {
        panic!("the attribute should parse as a submachine");
    };

    let factory = arguments.factory;

    assert_eq!(quote!(#factory).to_string(), "Self :: make_door");
}

#[test]
fn submachine_arguments_read_context() {
    let attribute: Attribute = parse_quote! {
        #[submachine(machine = door::Door, field = door, context = map_context)]
    };

    let Ok(Some(ItemAttribute::Submachine(arguments))) = parse_item_attribute(&attribute) else {
        panic!("the attribute should parse as a submachine");
    };

    let context = arguments.context;

    assert_eq!(quote!(#context).to_string(), "map_context");
}

#[test]
fn submachine_arguments_read_actions() {
    let attribute: Attribute = parse_quote! {
        #[submachine(machine = door::Door, field = door, entry_action = greet, exit_action = part)]
    };

    let Ok(Some(ItemAttribute::Submachine(arguments))) = parse_item_attribute(&attribute) else {
        panic!("the attribute should parse as a submachine");
    };

    assert!(arguments.entry_action.is_some_and(|name| name == "greet"));
    assert!(arguments.exit_action.is_some_and(|name| name == "part"));
    assert!(arguments.superstate.is_none());
}

#[test]
fn machine_arguments_read_submachine_identifier() {
    let arguments: MachineArgs =
        syn::parse_str("initial = State::a(), submachine_identifier = child").unwrap();

    assert!(
        arguments
            .submachine_identifier
            .is_some_and(|name| name == "child")
    );
    assert!(arguments.context_identifier.is_none());
}

#[test]
fn action_attribute_accepts_no_arguments() {
    let attribute: Attribute = parse_quote!(#[action]);

    assert!(matches!(
        parse_item_attribute(&attribute),
        Ok(Some(ItemAttribute::Action))
    ));
}

#[test]
fn exit_point_handler_attribute_accepts_no_arguments() {
    let bare: Attribute = parse_quote!(#[exit_point_handler]);
    let empty: Attribute = parse_quote!(#[exit_point_handler()]);
    let valued: Attribute = parse_quote!(#[exit_point_handler(on = done)]);

    assert!(matches!(
        parse_item_attribute(&bare),
        Ok(Some(ItemAttribute::ExitPointHandler))
    ));
    assert!(matches!(
        parse_item_attribute(&empty),
        Ok(Some(ItemAttribute::ExitPointHandler))
    ));

    let message = match parse_item_attribute(&valued) {
        Ok(_) => panic!("`#[exit_point_handler(on = done)]` should be rejected"),
        Err(error) => error.to_string(),
    };

    assert_eq!(
        message,
        "unknown argument `on`; this attribute takes no arguments"
    );
}

#[test]
fn machine_arguments_read_exit_point_identifier() {
    let arguments: MachineArgs =
        syn::parse_str("initial = State::a(), exit_point_identifier = done").unwrap();

    assert!(
        arguments
            .exit_point_identifier
            .is_some_and(|name| name == "done")
    );
    assert!(arguments.submachine_identifier.is_none());
    assert!(arguments.context_identifier.is_none());
}

#[test]
fn effect_handler_attribute_accepts_no_arguments() {
    let bare: Attribute = parse_quote!(#[effect_handler]);
    let valued: Attribute = parse_quote!(#[effect_handler(of = Log)]);

    assert!(matches!(
        parse_item_attribute(&bare),
        Ok(Some(ItemAttribute::EffectHandler))
    ));

    let message = match parse_item_attribute(&valued) {
        Ok(_) => panic!("`#[effect_handler(of = Log)]` should be rejected"),
        Err(error) => error.to_string(),
    };

    assert_eq!(
        message,
        "unknown argument `of`; this attribute takes no arguments"
    );
}

#[test]
fn initial_attribute_accepts_no_arguments() {
    let bare: Attribute = parse_quote!(#[initial]);
    let valued: Attribute = parse_quote!(#[initial(superstate = powered)]);

    assert!(matches!(
        parse_item_attribute(&bare),
        Ok(Some(ItemAttribute::Initial))
    ));

    let message = match parse_item_attribute(&valued) {
        Ok(_) => panic!("`#[initial(superstate = powered)]` should be rejected"),
        Err(error) => error.to_string(),
    };

    assert_eq!(
        message,
        "unknown argument `superstate`; this attribute takes no arguments"
    );
}

#[test]
fn machine_arguments_read_effect_and_effect_identifier() {
    let arguments: MachineArgs =
        syn::parse_str("initial = State::a(), effect = Log, effect_identifier = change").unwrap();

    assert_eq!(arguments.effect, Some(parse_quote!(Log)));
    assert!(
        arguments
            .effect_identifier
            .is_some_and(|name| name == "change")
    );
    assert!(arguments.context.is_none());
}

#[test]
fn machine_arguments_report_duplicate_effect() {
    let result = syn::parse_str::<MachineArgs>("initial = State::a(), effect = Log, effect = Log");

    let message = match result {
        Ok(_) => panic!("a second `effect` should be rejected"),
        Err(error) => error.to_string(),
    };

    assert_eq!(message, "duplicate `effect` item");
}

#[test]
fn machine_arguments_read_entry_point_and_identifier() {
    let arguments: MachineArgs =
        syn::parse_str("initial = State::a(), entry_point = Entry, entry_point_identifier = gate")
            .unwrap();

    assert_eq!(arguments.entry_point, Some(parse_quote!(Entry)));
    assert!(
        arguments
            .entry_point_identifier
            .is_some_and(|name| name == "gate")
    );
    assert!(arguments.exit_point.is_none());
    assert!(arguments.exit_point_identifier.is_none());
}

#[test]
fn foreign_attribute_is_ignored() {
    let attribute: Attribute = parse_quote!(#[inline]);

    assert!(matches!(parse_item_attribute(&attribute), Ok(None)));
}

fn item_attribute_error(attribute: &Attribute) -> String {
    match parse_item_attribute(attribute) {
        Ok(_) => panic!("the attribute should be rejected"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn final_state_arguments_read_every_key() {
    let attribute: Attribute = parse_quote!(#[final_state(name = Done, superstate = pouring)]);

    let Ok(Some(ItemAttribute::FinalState(arguments))) = parse_item_attribute(&attribute) else {
        panic!("the attribute should parse as a final state");
    };

    assert!(arguments.name.is_some_and(|name| name == "Done"));
    assert!(
        arguments
            .superstate
            .is_some_and(|superstate| superstate == "pouring")
    );
}

#[test]
fn final_state_rejects_action_storage_and_completion_keys() {
    let attributes: [(Attribute, &str); 4] = [
        (
            parse_quote!(#[final_state(entry_action = enter)]),
            "entry_action",
        ),
        (
            parse_quote!(#[final_state(exit_action = leave)]),
            "exit_action",
        ),
        (
            parse_quote!(#[final_state(local_storage(count: u8))]),
            "local_storage",
        ),
        (
            parse_quote!(#[final_state(completion = done)]),
            "completion",
        ),
    ];

    for (attribute, key) in attributes {
        assert_eq!(
            item_attribute_error(&attribute),
            format!(
                "unknown argument `{key}`; expected one of: `name`, `superstate`; final \
                 states have no actions, storage or completion"
            )
        );
    }
}

#[test]
fn final_state_rejects_other_keys_and_values() {
    let unknown: Attribute = parse_quote!(#[final_state(initial = State::idle())]);
    let value: Attribute = parse_quote!(#[final_state = done]);

    assert_eq!(
        item_attribute_error(&unknown),
        "unknown argument `initial`; expected one of: `name`, `superstate`"
    );
    assert_eq!(
        item_attribute_error(&value),
        "`#[final_state]` takes no value"
    );
}
