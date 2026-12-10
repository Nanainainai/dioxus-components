#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RouteAction {
    Absolute(String),
    Overlay(String),
}

impl RouteAction {
    pub fn navigate(&self) {
        #[cfg(feature = "router")]
        {
            match self {
                Self::Absolute(path) | Self::Overlay(path) => {
                    dioxus::router::navigator().push(path.as_str());
                }
            }
        }
        #[cfg(not(feature = "router"))]
        {
            let _ = self;
            tracing::warn!(
                "RouteAction used without the `router` feature enabled on dioxus-primitives"
            );
        }
    }
}
