use dioxus::prelude::*;
use dioxus_primitives::condition::{is_loading, on_error as on_error_state};
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;
use dioxus_primitives::shorthand::{use_shorthand_ctx, AsyncAction, ComponentState, EmitSignal, PropertyBinding, RouteAction, SaveStateScope, ShorthandCtx, SignalSubscription, TriggerEvent};

#[css_module("/src/components/button/style.css")]
struct Styles;

#[derive(Copy, Clone, PartialEq, Default)]
#[non_exhaustive]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

impl ButtonVariant {
    pub fn class(&self) -> &'static str {
        match self {
            ButtonVariant::Primary => "primary",
            ButtonVariant::Secondary => "secondary",
            ButtonVariant::Destructive => "destructive",
            ButtonVariant::Outline => "outline",
            ButtonVariant::Ghost => "ghost",
            ButtonVariant::Link => "link",
        }
    }
}

#[derive(Copy, Clone, PartialEq, Default)]
#[non_exhaustive]
pub enum ButtonSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Icon,
    IconXs,
    IconSm,
    IconLg,
}

impl ButtonSize {
    pub fn class(&self) -> &'static str {
        match self {
            ButtonSize::Xs => "xs",
            ButtonSize::Sm => "sm",
            ButtonSize::Default => "default",
            ButtonSize::Lg => "lg",
            ButtonSize::Icon => "icon",
            ButtonSize::IconXs => "icon-xs",
            ButtonSize::IconSm => "icon-sm",
            ButtonSize::IconLg => "icon-lg",
        }
    }
}

#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(into, default)] ctx: ShorthandCtx,
    #[props(default = true)] auto_state: bool,
    #[props(default)] state: Option<ComponentState>,
    #[props(default)] save_state_scope: SaveStateScope,
    #[props(default)] route: Option<RouteAction>,
    #[props(default)] emit_signal: Vec<EmitSignal>,
    #[props(default)] on_signal_received: Vec<SignalSubscription>,
    #[props(default)] property_bindings: Vec<PropertyBinding>,
    #[props(default)] on_async: Option<AsyncAction>,
    #[props(default)] on_success: Option<EventHandler<()>>,
    #[props(default)] on_error: Option<EventHandler<String>>,
    #[props(extends=GlobalAttributes)]
    #[props(extends=button)]
    attributes: Vec<Attribute>,
    onclick: Option<EventHandler<MouseEvent>>,
    onmousedown: Option<EventHandler<MouseEvent>>,
    onmouseup: Option<EventHandler<MouseEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    children: Element,
) -> Element {
    let _ = save_state_scope;
    let mut handle = use_shorthand_ctx(&ctx);

    let effective_state = match (state, auto_state) {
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

    let mut base = attributes!(button {
        class: Styles::dx_button,
        "data-style": variant.class(),
        "data-size": size.class(),
        "data-state": effective_state.as_str(),
    });
    if effective_state.is_disabled() {
        base.extend(attributes!(button { disabled: true }));
    }
    if effective_state.is_loading() {
        base.extend(attributes!(button { "aria-busy": "true" }));
    }
    if effective_state.is_error() {
        base.extend(attributes!(button { "aria-invalid": "true" }));
    }
    if effective_state.is_active() {
        base.extend(attributes!(button { "aria-pressed": "true" }));
    }

    let merged = merge_attributes(vec![base, attributes]);
    handle.sync_meta(&merged, &on_signal_received);
    handle.sync_bindings(&property_bindings);

    let emit_hover = emit_signal.clone();
    let emit_focus = emit_signal.clone();

    rsx! {
        button {
            onclick: move |event| {
                if effective_state.is_disabled() {
                    return;
                }

                if let Some(f) = &onclick {
                    f.call(event);
                }

                handle.emit_for(TriggerEvent::Click, &emit_signal);

                if let Some(action) = on_async.clone() {
                    let gen = handle.begin_async();
                    let fut = action.call(());
                    let route_after = route.clone();

                    spawn(async move {
                        match fut.await {
                            Ok(()) => {
                                if handle.finish_async_ok(gen) {
                                    if let Some(ok_cb) = on_success {
                                        ok_cb.call(());
                                    }

                                    if let Some(r) = route_after {
                                        r.navigate();
                                    }
                                }
                            }
                            Err(err) => {
                                if handle.finish_async_err(gen) {
                                    if let Some(err_cb) = on_error {
                                        err_cb.call(err);
                                    }
                                }
                            }
                        }
                    });
                } else if let Some(r) = &route {
                    r.navigate();
                }
            },
            onmouseenter: move |_| {
                if !effective_state.is_disabled() {
                    handle.emit_for(TriggerEvent::Hover, &emit_hover);
                }
            },
            onfocus: move |_| {
                if !effective_state.is_disabled() {
                    handle.emit_for(TriggerEvent::Focus, &emit_focus);
                }
            },
            onmousedown: move |event| {
                if let Some(f) = &onmousedown {
                    f.call(event);
                }
            },
            onmouseup: move |event| {
                if let Some(f) = &onmouseup {
                    f.call(event);
                }
            },
            onkeydown: move |event| {
                if let Some(f) = &onkeydown {
                    f.call(event);
                }
            },
            ..merged,
            {children}
        }
    }
}
