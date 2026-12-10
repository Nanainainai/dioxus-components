The Textarea component allows users to enter multi-line text with built-in support for state persistence, validation, scoped signals, and async actions.

## Component Structure

```rust
Textarea {
    placeholder: "Write a note...",
}
```

Rendered DOM attributes:

* `data-slot`: `"textarea"`
* `data-style`: `"default"` | `"fade"` | `"outline"` | `"ghost"`
* `data-state`: `"idle"` | `"active"` | `"hover"` | `"focus"` | `"disabled"` | `"loading"` | `"error"`
* `data-loading`: `"true"` + `"aria-busy": "true"` (when loading)
* `data-error`: `"true"` + `"aria-invalid": "true"` (when error or validation fails)

## Shorthand Attributes

| Attribute | Type | Default | Description |
| --- | --- | --- | --- |
| `value` | `Option<String>` | `None` | Controlled value |
| `default_value` | `String` | `""` | Default uncontrolled value |
| `on_value_change` | `Option<EventHandler<String>>` | `None` | Callback fired when the text value changes |
| `ctx` | `ShorthandCtx` | `None` | String key (`"my-id"`) or `ShorthandHandle` from `use_shorthand(id)` for persistence, bus targeting, and condition checks |
| `state` | `Option<ComponentState>` | `None` | Custom/override state (`Idle`, `Disabled`, `Loading`, `Error`) |
| `auto_state` | `bool` | `true` | Automatically sets `Loading` and `Error` during/after `on_async` or `validate` |
| `save_state_scope` | `SaveStateScope` | `Component` | Persistence scope (`Component`, `Route`, `Time(Duration)`, `Reload`) |
| `emit_signal` | `Vec<EmitSignal>` | `[]` | Scoped signals emitted on `OnChange`, `OnHover`, or `OnFocus` |
| `on_signal_received` | `Vec<SignalSubscription>` | `[]` | Named signal subscriptions required to receive scoped signals |
| `bind_value` | `Option<String>` | `None` | Signal name whose `String` payload updates the textarea value |
| `property_bindings` | `Vec<PropertyBinding>` | `[]` | Explicit typed property bindings invoked by incoming signals |
| `validate` | `Option<Callback<String, Result<(), String>>>` | `None` | Synchronous validator that toggles `Error` state on failure |
| `on_async` | `Option<AsyncStringAction>` | `None` | Async callback triggered on `onchange` with the current text |
| `on_success` | `Option<EventHandler<()>>` | `None` | Callback invoked when `on_async` returns `Ok(())` |
| `on_error` | `Option<EventHandler<String>>` | `None` | Callback invoked when `on_async` returns `Err(msg)` |
