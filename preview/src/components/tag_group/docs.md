# Tag group

A Tag Group is a focusable group of tags (labels, categories, filters and similar items) with keyboard navigation, optional selection and removal.

## Structure

Single selection with [`TagGroup`](component.rs):

```rust
TagGroup {
    value: Some(value.into()),
    on_value_change: move |value| { /* ... */ },
    TagGroupLabel { "Labels" }
    TagList {
        TagGroupEmpty { "No tags" }
        Tag { index: 0usize, value: "bug", "bug" RemoveButton {} }
        Tag { index: 1usize, value: "feature", disabled: true, "feature" }
    }
}
```

## Shorthand Attributes

| Attribute | Type | Default | Description |
| --- | --- | --- | --- |
| `ctx` | `ShorthandCtx` | `None` | String key (`"my-id"`) or `ShorthandHandle` from `use_shorthand(id)` for persistence, bus targeting, and condition checks |
| `state` | `Option<ComponentState>` | `None` | Custom/override state (`Idle`, `Disabled`, `Loading`, `Error`) |
| `auto_state` | `bool` | `true` | Automatically sets `Loading` and `Error` from the shorthand handle |
| `on_signal_received` | `Vec<SignalSubscription>` | `[]` | Named signal subscriptions required to receive scoped signals |
| `property_bindings` | `Vec<PropertyBinding>` | `[]` | Explicit typed property bindings invoked by incoming signals |
