The Skeleton component is used to display a placeholder preview of content before the data gets loaded. This helps improve perceived performance and provides users with a visual indication that content is being loaded.

## Component Structure

```rust
Skeleton {
    // Accepts all GlobalAttributes, commonly used with style for sizing
    style: "width: 15rem; height: 1rem;",
}
```

## Shorthand Usage

Any component function can also use `#[shorthand("ComponentId")]` (re-exported as `dioxus_primitives::shorthand_component`) to automatically register its mounted instance with the shared shorthand runtime bus and expose `use_shorthand("ComponentId")` conditions.
