The Badge is a component designed to display small, distinct labels that help highlight important content or status indicators. Perfect for use cases like notifications, status labels, or categorization.

## Component Structure

```rust
Badge {
    {children}
}
```

## Shorthand Usage

Any component function can also use `#[shorthand("ComponentId")]` (re-exported as `dioxus_primitives::shorthand_component`) to automatically register its mounted instance with the shared shorthand runtime bus and expose `use_shorthand("ComponentId")` conditions.
