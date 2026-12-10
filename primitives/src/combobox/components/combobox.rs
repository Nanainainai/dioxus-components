//! Root combobox component.

use crate::shorthand::{effective_state as resolve_effective_state, use_shorthand, use_shorthand_ctx, ComponentState, EmitSignal, PropertyBinding, ShorthandCtx, SignalSubscription, TriggerEvent};
use dioxus::prelude::*;

use super::super::context::{default_combobox_filter, ComboboxContext};
use crate::{
    selectable::{
        use_selectable_root, use_single_selectable_value, RcPartialEqValue, SelectionMode,
    },
    use_controlled, Controlled,
};

/// Props for [`Combobox`].
#[derive(Props, Clone, PartialEq)]
pub struct ComboboxProps<T: Clone + PartialEq + 'static = String> {
    /// The controlled value. If supplied, the combobox is controlled
    /// and the signal's `None` value means no option is selected.
    #[props(default)]
    pub value: Option<ReadSignal<Option<T>>>,

    /// The default uncontrolled value.
    #[props(default)]
    pub default_value: Option<T>,

    /// Callback fired when the value changes.
    #[props(default)]
    pub on_value_change: Callback<Option<T>>,

    /// Whether the combobox is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// The controlled open state of the popup.
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,

    /// The initial open state when uncontrolled.
    #[props(default)]
    pub default_open: ReadSignal<bool>,

    /// Callback fired when the popup open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,

    /// The controlled text query used to filter options.
    #[props(default)]
    pub query: ReadSignal<Option<String>>,

    /// The initial text query when uncontrolled.
    #[props(default)]
    pub default_query: ReadSignal<String>,

    /// Callback fired when the text query changes.
    #[props(default)]
    pub on_query_change: Callback<String>,

    /// Whether arrow-key navigation should wrap.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,

    /// Custom filter callback. Receives `(query, option_text_value)`.
    #[props(default = Callback::new(|(q, t): (String, String)| default_combobox_filter(&q, &t)))]
    pub filter: Callback<(String, String), bool>,

    /// Handle from `use_shorthand(id)` for isolated condition checks.
    #[props(into, default)]
    pub ctx: ShorthandCtx,

    /// Custom or override component state.
    #[props(default)]
    pub state: Option<ComponentState>,

    /// Automatically reflects Loading and Error state from the shorthand handle.
    #[props(default = true)]
    pub auto_state: bool,

    /// Scoped signals emitted when value or open state changes.
    #[props(default)]
    pub emit_signal: Vec<EmitSignal>,

    /// Named signal subscriptions accepted by this component.
    #[props(default)]
    pub on_signal_received: Vec<SignalSubscription>,

    /// Explicit property bindings invoked by incoming signals.
    #[props(default)]
    pub property_bindings: Vec<PropertyBinding>,

    /// Additional attributes for the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Children.
    pub children: Element,
}

fn use_combobox_root(
    values: Memo<Vec<RcPartialEqValue>>,
    set_value: Callback<RcPartialEqValue>,
    disabled: ReadSignal<bool>,
    roving_loop: ReadSignal<bool>,
    open: Controlled<bool>,
    query: Controlled<String>,
    filter: Callback<(String, String), bool>,
) -> Memo<bool> {
    let selectable = use_selectable_root(
        values,
        set_value,
        SelectionMode::Single,
        disabled,
        roving_loop,
        open,
    );
    let (query, set_query) = use_controlled(query.value, query.default.cloned(), query.on_change);
    let open = selectable.open;

    use_context_provider(|| ComboboxContext {
        selectable,
        query,
        set_query,
        filter,
    });

    open
}

/// A single-select autocomplete input with a filterable popup list.
#[component]
pub fn Combobox<T: Clone + PartialEq + 'static>(props: ComboboxProps<T>) -> Element {
    let handle = use_shorthand_ctx(&props.ctx);
    let effective_state = resolve_effective_state(handle, props.state, props.auto_state);
    handle.sync_meta(&props.attributes, &props.on_signal_received);
    handle.sync_bindings(&props.property_bindings);

    let emit_val = props.emit_signal.clone();
    let on_value_change = props.on_value_change;
    let wrapped_value_change = Callback::new(move |next: Option<T>| {
        on_value_change.call(next);
        let mut h = handle;
        h.emit_for(TriggerEvent::Change, &emit_val);
    });

    let emit_open = props.emit_signal.clone();
    let on_open_change = props.on_open_change;
    let wrapped_open_change = Callback::new(move |next: bool| {
        on_open_change.call(next);
        let mut h = handle;
        h.emit_for(
            if next { TriggerEvent::Open } else { TriggerEvent::Close },
            &emit_open,
        );
    });

    let (selected, set_value) = use_single_selectable_value(
        props.value,
        props.default_value,
        wrapped_value_change,
        "combobox",
    );

    let open = use_combobox_root(
        selected,
        set_value,
        props.disabled,
        props.roving_loop,
        Controlled {
            value: props.open,
            default: props.default_open,
            on_change: wrapped_open_change,
        },
        Controlled {
            value: props.query,
            default: props.default_query,
            on_change: props.on_query_change,
        },
        props.filter,
    );

    rsx! {
        div {
            "data-state": if open() { "open" } else { "closed" },
            "data-disabled": (props.disabled)() || effective_state.is_disabled(),
            "data-status": effective_state.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}
