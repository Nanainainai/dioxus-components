use dioxus::prelude::*;
use dioxus_primitives::progress::{self, ProgressProps};

#[css_module("/src/components/progress/style.css")]
struct Styles;

#[component]
pub fn Progress(props: ProgressProps) -> Element {
    rsx! {
        progress::Progress {
            class: Styles::dx_progress,
            value: props.value,
            max: props.max,
            ctx: props.ctx,
            state: props.state,
            auto_state: props.auto_state,
            on_signal_received: props.on_signal_received,
            property_bindings: props.property_bindings,
            attributes: props.attributes,
            progress::ProgressIndicator { class: Styles::dx_progress_indicator }
        }
    }
}
