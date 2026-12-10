// Defines the `Switch` component and its sub-components.

use crate::condition::{is_loading, on_error as on_error_state};
use crate::shorthand::{use_scoped_state, use_shorthand_ctx, AsyncToggleAction, ComponentState, EmitSignal, SaveStateScope, PropertyBinding, ShorthandCtx, SignalSubscription, TriggerEvent};
use crate::use_controlled;
use dioxus_core::prelude::*;
use std::rc::Rc;

/// The props for the [`Switch`] component.
#[derive(Props, Clone, PartialEq)]
pub struct SwitchProps {
    /// The controlled checked state of the switch.
    pub checked: ReadSignal<Option<bool>>,

    /// The default checked state when uncontrolled.
    #[props(default = false)]
    pub default_checked: bool,

    /// Whether the switch is disabled.
    #[props(default = ReadSignal::new(Signal::new(false)))]
    pub disabled: ReadSignal<bool>,

    /// Whether the switch is required in a form.
    #[props(default)]
    pub required: ReadSignal<bool>,

    /// The name attribute for form submission.
    #[props(default)]
    pub name: ReadSignal<String>,

    /// The value attribute for form submission.
    #[props(default = ReadSignal::new(Signal::new(String::from("on"))))]
    pub value: ReadSignal<String>,

    /// Callback fired when the checked state changes.
    #[props(default)]
    pub on_checked_change: Callback<bool>,

    /// Optional shorthand context handle.
    #[props(into, default)]
    pub ctx: ShorthandCtx,

    /// Whether automatic loading and error states are enabled.
    #[props(default = true)]
    pub auto_state: bool,

    /// Explicit component state override.
    #[props(default)]
    pub state: Option<ComponentState>,

    /// Scope used to persist the switch state.
    #[props(default)]
    pub save_state_scope: SaveStateScope,

    /// Signals emitted by switch interactions.
    #[props(default)]
    pub emit_signal: Vec<EmitSignal>,

    /// Signal subscriptions received by this switch.
    #[props(default)]
    pub on_signal_received: Vec<SignalSubscription>,

    /// Optional signal name bound to this switch's `checked` property.
    #[props(default)]
    pub bind_checked: Option<String>,

    /// Explicit property bindings invoked by incoming signals.
    #[props(default)]
    pub property_bindings: Vec<PropertyBinding>,

    /// Optional asynchronous action executed when toggling.
    #[props(default)]
    pub on_async: Option<AsyncToggleAction>,

    /// Whether to update the state before the asynchronous action completes.
    #[props(default = true)]
    pub optimistic: bool,

    /// Callback fired when the asynchronous action succeeds.
    #[props(default)]
    pub on_success: Option<EventHandler<()>>,

    /// Callback fired when the asynchronous action fails.
    #[props(default)]
    pub on_error: Option<EventHandler<String>>,

    /// Additional attributes to apply to the switch element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the switch component.
    pub children: Element,
}

/// # Switch
///
/// A toggle control that supports controlled and uncontrolled state,
/// persistence, shorthand interactions, and optional asynchronous actions.
///
/// ## Styling
///
/// The `Switch` component defines the following data attributes:
/// - `data-state`: Indicates the checked state (`checked` or `unchecked`).
/// - `data-status`: Indicates the component status.
/// - `data-disabled`: Indicates whether the switch is disabled.
/// - `data-loading`: Indicates whether an asynchronous action is running.
/// - `data-error`: Indicates whether the shorthand context has an error.
#[component]
pub fn Switch(props: SwitchProps) -> Element {
    let mut handle = use_shorthand_ctx(&props.ctx);

    let mut persisted =
        use_scoped_state(&props.save_state_scope, props.ctx.key().as_deref(), || {
            props.default_checked
        });

    let (checked, set_checked) =
        use_controlled(props.checked, *persisted.read(), props.on_checked_change);

    let current_checked = checked();
    handle.set_checked(current_checked);
    handle.sync_meta(&props.attributes, &props.on_signal_received);

    let mut bindings = props.property_bindings.clone();
    if let Some(signal_name) = &props.bind_checked {
        bindings.push(PropertyBinding::bind_bool(
            signal_name.clone(),
            "checked",
            Callback::new(move |val| {
                persisted.set(val);
                set_checked.call(val);
            }),
        ));
    }
    handle.sync_bindings(&bindings);

    let effective_state = match (props.state, props.auto_state) {
        (Some(explicit), false) => explicit,
        (Some(explicit), true) if !matches!(explicit, ComponentState::Idle) => explicit,
        (_, true) => {
            if is_loading(handle) {
                ComponentState::Loading
            } else if on_error_state(handle) {
                ComponentState::Error
            } else {
                ComponentState::Idle
            }
        }
        (None, false) => ComponentState::Idle,
    };

    let loading = effective_state.is_loading();
    let has_error = effective_state.is_error();
    let is_disabled = (props.disabled)() || effective_state.is_disabled();

    // Safari and Firefox on macOS do not focus <button> on click by default.
    // Capture a mounted ref so we can explicitly focus on click.
    let mut button_ref: Signal<Option<Rc<MountedData>>> = use_signal(|| None);

    let emit_click = props.emit_signal.clone();
    let emit_hover = props.emit_signal.clone();
    let emit_focus = props.emit_signal.clone();

    let on_async = props.on_async.clone();
    let optimistic = props.optimistic;
    let on_success = props.on_success;
    let on_error = props.on_error;

    rsx! {
        button {
            type: "button",
            role: "switch",
            value: props.value,
            aria_checked: current_checked,
            aria_required: props.required,
            aria_busy: if loading { Some("true") } else { None },
            aria_invalid: if has_error { Some("true") } else { None },
            disabled: is_disabled,

            "data-state": if current_checked { "checked" } else { "unchecked" },
            "data-status": effective_state.as_str(),
            "data-disabled": if is_disabled { "true" } else { "false" },
            "data-loading": if loading { Some("true") } else { None },
            "data-error": if has_error { Some("true") } else { None },

            onmounted: move |evt| {
                button_ref.set(Some(evt.data()));
            },

            onclick: move |_| {
                if is_disabled {
                    return;
                }

                let prev_checked = checked();
                let new_checked = !prev_checked;

                handle.emit_for(TriggerEvent::Click, &emit_click);

                if let Some(action) = on_async.clone() {
                    let gen = handle.begin_async();

                    if optimistic {
                        persisted.set(new_checked);
                        set_checked.call(new_checked);

                        handle.emit_for(
                            TriggerEvent::Toggle(new_checked),
                            &emit_click,
                        );
                    }

                    let fut = action.call(new_checked);
                    let mut task_handle = handle;
                    let mut task_persisted = persisted;
                    let task_set_checked = set_checked;
                    let task_emit = emit_click.clone();

                    spawn(async move {
                        match fut.await {
                            Ok(()) => {
                                if task_handle.finish_async_ok(gen) {
                                    if !optimistic {
                                        task_persisted.set(new_checked);
                                        task_set_checked.call(new_checked);

                                        task_handle.emit_for(
                                            TriggerEvent::Toggle(new_checked),
                                            &task_emit,
                                        );
                                    }

                                    if let Some(callback) = on_success {
                                        callback.call(());
                                    }
                                }
                            }
                            Err(err) => {
                                if task_handle.finish_async_err(gen) {
                                    if optimistic {
                                        task_persisted.set(prev_checked);
                                        task_set_checked.call(prev_checked);
                                    }

                                    if let Some(callback) = on_error {
                                        callback.call(err);
                                    }
                                }
                            }
                        }
                    });
                } else {
                    persisted.set(new_checked);
                    set_checked.call(new_checked);

                    handle.emit_for(
                        TriggerEvent::Toggle(new_checked),
                        &emit_click,
                    );
                }

                if let Some(node) = button_ref() {
                    spawn(async move {
                        let _ = node.set_focus(true).await;
                    });
                }
            },

            onmouseenter: move |_| {
                if !is_disabled {
                    handle.emit_for(TriggerEvent::Hover, &emit_hover);
                }
            },

            onfocus: move |_| {
                if !is_disabled {
                    handle.emit_for(TriggerEvent::Focus, &emit_focus);
                }
            },

            // Switches should only toggle on Space, not Enter.
            onkeydown: move |e| {
                if e.key() == Key::Named(NamedKey::Enter) {
                    e.prevent_default();
                }
            },

            ..props.attributes,
            {props.children}
        }

        // Hidden input for form submission.
        input {
            type: "checkbox",
            aria_hidden: true,
            tabindex: -1,
            name: props.name,
            value: props.value,
            checked: current_checked,
            disabled: is_disabled,
            style: "transform: translateX(-100%); position: absolute; pointer-events: none; opacity: 0; margin: 0; width: 0; height: 0;",
        }
    }
}

/// The props for the [`SwitchThumb`] component.
#[derive(Props, Clone, PartialEq)]
pub struct SwitchThumbProps {
    /// Additional attributes to apply to the thumb element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the thumb component.
    pub children: Element,
}

/// # SwitchThumb
///
/// The `SwitchThumb` component represents the visual thumb indicator that moves
/// when the switch is toggled.
///
/// This must be used inside a [`Switch`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::switch::{Switch, SwitchThumb};
///
/// #[component]
/// fn Demo() -> Element {
///     let mut checked = use_signal(|| false);
///
///     rsx! {
///         Switch {
///             checked: checked(),
///             aria_label: "Switch Demo",
///             SwitchThumb {}
///         }
///     }
/// }
/// ```
#[component]
pub fn SwitchThumb(props: SwitchThumbProps) -> Element {
    rsx! {
        span {
            ..props.attributes,
            {props.children}
        }
    }
}
