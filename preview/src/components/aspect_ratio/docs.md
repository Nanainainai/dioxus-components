The AspectRatio component is used to maintain a specific aspect ratio for its children. This is particularly useful for responsive designs where you want to ensure that an element retains its proportions regardless of the screen size.

## Component Structure

```rust
AspectRatio {
    // The aspect ratio to maintain (width / height)
    ratio: 4. / 3.,
    // The children of the AspectRatio component will be rendered within it.
    {children}
}
```

## Shorthand Usage

Any component function can also use `#[shorthand("ComponentId")]` (re-exported as `dioxus_primitives::shorthand_component`) to automatically register its mounted instance with the shared shorthand runtime bus and expose `use_shorthand("ComponentId")` conditions.
