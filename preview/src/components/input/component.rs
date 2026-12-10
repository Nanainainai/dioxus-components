use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;
use dioxus_primitives::shorthand::{effective_state as resolve_effective_state, use_scoped_state, use_shorthand_ctx, AsyncStringAction, ComponentState, EmitSignal, PropertyBinding, SaveStateScope, ShorthandCtx, SignalPayload, SignalSubscription, TriggerEvent};

#[css_module("/src/components/input/style.css")]
struct Styles;

#[component]
pub fn Input(
    #[props(default)] value: ReadSignal<String>,
    #[props(default)] default_value: String,
    #[props(default)] on_value_change: Option<EventHandler<String>>,
    #[props(into, default)] ctx: ShorthandCtx,
    #[props(default = true)] auto_state: bool,
    #[props(default)] state: Option<ComponentState>,
    #[props(default)] save_state_scope: SaveStateScope,
    #[props(default)] emit_signal: Vec<EmitSignal>,
    #[props(default)] on_signal_received: Vec<SignalSubscription>,
    #[props(default)] bind_value: Option<String>,
    #[props(default)] property_bindings: Vec<PropertyBinding>,
    #[props(default)] validate: Option<Callback<String, Result<(), String>>>,
    #[props(default)] format: Option<Callback<String, String>>,
    #[props(default)] accepted_value: Option<Callback<String, bool>>,
    #[props(default)] on_async: Option<AsyncStringAction>,
    #[props(default)] on_success: Option<EventHandler<()>>,
    #[props(default)] on_error: Option<EventHandler<String>>,
    oninput: Option<EventHandler<FormEvent>>,
    onchange: Option<EventHandler<FormEvent>>,
    oninvalid: Option<EventHandler<FormEvent>>,
    onselect: Option<EventHandler<SelectionEvent>>,
    onselectionchange: Option<EventHandler<SelectionEvent>>,
    onfocus: Option<EventHandler<FocusEvent>>,
    onblur: Option<EventHandler<FocusEvent>>,
    onfocusin: Option<EventHandler<FocusEvent>>,
    onfocusout: Option<EventHandler<FocusEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    onkeypress: Option<EventHandler<KeyboardEvent>>,
    onkeyup: Option<EventHandler<KeyboardEvent>>,
    onwheel: Option<EventHandler<WheelEvent>>,
    oncompositionstart: Option<EventHandler<CompositionEvent>>,
    oncompositionupdate: Option<EventHandler<CompositionEvent>>,
    oncompositionend: Option<EventHandler<CompositionEvent>>,
    oncopy: Option<EventHandler<ClipboardEvent>>,
    oncut: Option<EventHandler<ClipboardEvent>>,
    onpaste: Option<EventHandler<ClipboardEvent>>,
    #[props(extends=GlobalAttributes)]
    #[props(extends=input)]
    attributes: Vec<Attribute>,
    #[props(default)] children: Element,
) -> Element {
    let mut handle = use_shorthand_ctx(&ctx);

    let prop_value = value();
    let mut persisted = use_scoped_state(&save_state_scope, ctx.key().as_deref(), || {
        if !prop_value.is_empty() {
            prop_value.clone()
        } else {
            default_value.clone()
        }
    });
    let mut prev_prop_value = use_signal(|| prop_value.clone());
    if *prev_prop_value.read() != prop_value {
        prev_prop_value.set(prop_value.clone());
        persisted.set(prop_value.clone());
    }
    let mut validation_error = use_signal(|| Option::<String>::None);

    let controlled_active = !prop_value.is_empty()
        || !default_value.is_empty()
        || bind_value.is_some()
        || ctx.key().is_some()
        || format.is_some()
        || accepted_value.is_some();

    let current_value = persisted.read().clone();

    let mut bindings = property_bindings.clone();
    if let Some(signal_name) = &bind_value {
        bindings.push(PropertyBinding::bind_string(
            signal_name.clone(),
            "value",
            Callback::new(move |next: String| {
                persisted.set(next.clone());
                if let Some(cb) = &on_value_change {
                    cb.call(next);
                }
            }),
        ));
    }

    let mut effective_state = resolve_effective_state(handle, state, auto_state);
    if validation_error.read().is_some()
        && auto_state
        && matches!(effective_state, ComponentState::Idle)
    {
        effective_state = ComponentState::Error;
    }

    let mut base = attributes!(input {
        class: Styles::dx_input,
        "data-state": effective_state.as_str(),
    });
    if controlled_active {
        base.extend(attributes!(input { value: current_value.clone() }));
    }
    if effective_state.is_disabled() {
        base.extend(attributes!(input { disabled: true }));
    }
    if effective_state.is_loading() {
        base.extend(attributes!(input {
            "data-loading": "true",
            "aria-busy": "true",
        }));
    }
    if effective_state.is_error() {
        base.extend(attributes!(input {
            "data-error": "true",
            "aria-invalid": "true",
        }));
    }

    let merged = merge_attributes(vec![base, attributes]);
    handle.sync_meta(&merged, &on_signal_received);
    handle.sync_bindings(&bindings);

    let emit_input = emit_signal.clone();
    let emit_change = emit_signal.clone();
    let emit_hover = emit_signal.clone();
    let emit_focus = emit_signal.clone();

    rsx! {
        input {
            oninput: move |e: FormEvent| {
                if effective_state.is_disabled() {
                    return;
                }
                let raw = e.value();
                if let Some(filter) = &accepted_value {
                    if !filter.call(raw.clone()) {
                        return;
                    }
                }
                let next = match &format {
                    Some(fmt) => fmt.call(raw),
                    None => raw,
                };
                if let Some(validator) = &validate {
                    match validator.call(next.clone()) {
                        Ok(()) => validation_error.set(None),
                        Err(msg) => validation_error.set(Some(msg)),
                    }
                }
                persisted.set(next.clone());
                if let Some(cb) = &on_value_change {
                    cb.call(next.clone());
                }
                handle.emit_for_with_value(
                    TriggerEvent::Change,
                    &emit_input,
                    SignalPayload::String(next),
                );
                if let Some(callback) = &oninput {
                    callback.call(e);
                }
            },
            onchange: move |e: FormEvent| {
                if effective_state.is_disabled() {
                    return;
                }
                let next = e.value();
                if let Some(validator) = &validate {
                    match validator.call(next.clone()) {
                        Ok(()) => validation_error.set(None),
                        Err(msg) => validation_error.set(Some(msg)),
                    }
                }
                handle.emit_for_with_value(
                    TriggerEvent::Change,
                    &emit_change,
                    SignalPayload::String(next.clone()),
                );
                if let Some(action) = on_async.clone() {
                    let mut h = handle;
                    let gen = h.begin_async();
                    let fut = action.call(next);
                    spawn(async move {
                        match fut.await {
                            Ok(()) => {
                                if h.finish_async_ok(gen) {
                                    if let Some(ok_cb) = on_success {
                                        ok_cb.call(());
                                    }
                                }
                            }
                            Err(err) => {
                                if h.finish_async_err(gen) {
                                    if let Some(err_cb) = on_error {
                                        err_cb.call(err);
                                    }
                                }
                            }
                        }
                    });
                }
                if let Some(callback) = &onchange {
                    callback.call(e);
                }
            },
            onmouseenter: move |_| {
                if !effective_state.is_disabled() {
                    handle.emit_for(TriggerEvent::Hover, &emit_hover);
                }
            },
            oninvalid: move |e| _ = oninvalid.map(|callback| callback(e)),
            onselect: move |e| _ = onselect.map(|callback| callback(e)),
            onselectionchange: move |e| _ = onselectionchange.map(|callback| callback(e)),
            onfocus: move |e| {
                if !effective_state.is_disabled() {
                    handle.emit_for(TriggerEvent::Focus, &emit_focus);
                }
                _ = onfocus.map(|callback| callback(e));
            },
            onblur: move |e| _ = onblur.map(|callback| callback(e)),
            onfocusin: move |e| _ = onfocusin.map(|callback| callback(e)),
            onfocusout: move |e| _ = onfocusout.map(|callback| callback(e)),
            onkeydown: move |e| _ = onkeydown.map(|callback| callback(e)),
            onkeypress: move |e| _ = onkeypress.map(|callback| callback(e)),
            onkeyup: move |e| _ = onkeyup.map(|callback| callback(e)),
            onwheel: move |e| _ = onwheel.map(|callback| callback(e)),
            oncompositionstart: move |e| _ = oncompositionstart.map(|callback| callback(e)),
            oncompositionupdate: move |e| _ = oncompositionupdate.map(|callback| callback(e)),
            oncompositionend: move |e| _ = oncompositionend.map(|callback| callback(e)),
            oncopy: move |e| _ = oncopy.map(|callback| callback(e)),
            oncut: move |e| _ = oncut.map(|callback| callback(e)),
            onpaste: move |e| _ = onpaste.map(|callback| callback(e)),
            ..merged,
            {children}
        }
    }
}
