use std::fmt;

/// Identifies which component an attribute path addresses.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AttributeTarget {
    /// The component whose shorthand handle is performing the operation.
    SelfComponent,

    /// Another registered component, addressed by its component ID.
    Component(String),
}

/// One segment of an attribute path.
///
/// An optional index addresses an element within an indexed property:
/// `children[1]` becomes `name = "children", index = Some(1)`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AttributeSegment {
    pub name: String,
    pub index: Option<usize>,
}

/// A parsed path to a component property or an exposed nested property.
///
/// Examples:
/// - `self.pressed`
/// - `self.children[1]`
/// - `self.div.image.src`
/// - `SaveButton.title`
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AttributePath {
    pub target: AttributeTarget,
    pub segments: Vec<AttributeSegment>,
    original: String,
}

/// Errors produced while parsing an attribute path.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AttributePathError {
    EmptyPath,
    MissingProperty,
    InvalidTarget(String),
    InvalidSegment(String),
    InvalidIndex(String),
}

impl fmt::Display for AttributePathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPath => write!(f, "attribute path cannot be empty"),
            Self::MissingProperty => {
                write!(f, "attribute path must identify a property")
            }
            Self::InvalidTarget(target) => {
                write!(f, "invalid attribute path target: {target}")
            }
            Self::InvalidSegment(segment) => {
                write!(f, "invalid attribute path segment: {segment}")
            }
            Self::InvalidIndex(index) => {
                write!(f, "invalid attribute path index: {index}")
            }
        }
    }
}

impl std::error::Error for AttributePathError {}

impl AttributePath {
    /// Parses a self-relative or component-relative attribute path.
    ///
    /// The first path segment identifies the target:
    /// - `self` addresses the current component.
    /// - Any other valid identifier addresses a registered component.
    pub fn parse(path: impl Into<String>) -> Result<Self, AttributePathError> {
        let original = path.into();
        let path = original.trim();

        if path.is_empty() {
            return Err(AttributePathError::EmptyPath);
        }

        let mut parts = path.split('.');
        let target_name = parts.next().unwrap_or_default();

        if !is_valid_identifier(target_name) {
            return Err(AttributePathError::InvalidTarget(target_name.to_string()));
        }

        let target = if target_name == "self" {
            AttributeTarget::SelfComponent
        } else {
            AttributeTarget::Component(target_name.to_string())
        };

        let mut segments = Vec::new();

        for part in parts {
            if part.is_empty() {
                return Err(AttributePathError::InvalidSegment(part.to_string()));
            }

            segments.push(parse_segment(part)?);
        }

        if segments.is_empty() {
            return Err(AttributePathError::MissingProperty);
        }

        Ok(Self {
            target,
            segments,
            original,
        })
    }

    /// Returns the original path string.
    pub fn as_str(&self) -> &str {
        &self.original
    }

    /// Returns the final property segment.
    pub fn property(&self) -> &AttributeSegment {
        self.segments
            .last()
            .expect("AttributePath always contains at least one property")
    }

    /// Returns the path segments leading to the final property.
    pub fn parent_segments(&self) -> &[AttributeSegment] {
        &self.segments[..self.segments.len() - 1]
    }
}

fn parse_segment(segment: &str) -> Result<AttributeSegment, AttributePathError> {
    let Some(open_bracket) = segment.find('[') else {
        if !is_valid_identifier(segment) {
            return Err(AttributePathError::InvalidSegment(segment.to_string()));
        }

        return Ok(AttributeSegment {
            name: segment.to_string(),
            index: None,
        });
    };

    if !segment.ends_with(']') || segment[open_bracket + 1..segment.len() - 1].contains(['[', ']'])
    {
        return Err(AttributePathError::InvalidSegment(segment.to_string()));
    }

    let name = &segment[..open_bracket];
    let index = &segment[open_bracket + 1..segment.len() - 1];

    if !is_valid_identifier(name) {
        return Err(AttributePathError::InvalidSegment(segment.to_string()));
    }

    let index = index
        .parse::<usize>()
        .map_err(|_| AttributePathError::InvalidIndex(index.to_string()))?;

    Ok(AttributeSegment {
        name: name.to_string(),
        index: Some(index),
    })
}

fn is_valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_paths() {
        let p1 = AttributePath::parse("self.pressed").unwrap();
        assert_eq!(p1.target, AttributeTarget::SelfComponent);
        assert_eq!(p1.property().name, "pressed");
        assert_eq!(p1.property().index, None);

        let p2 = AttributePath::parse("self.children[1]").unwrap();
        assert_eq!(p2.property().name, "children");
        assert_eq!(p2.property().index, Some(1));

        let p3 = AttributePath::parse("SaveButton.div.image.src").unwrap();
        assert_eq!(p3.target, AttributeTarget::Component("SaveButton".into()));
        assert_eq!(p3.segments.len(), 3);
        assert_eq!(p3.property().name, "src");
    }

    #[test]
    fn rejects_malformed_paths() {
        assert_eq!(AttributePath::parse(""), Err(AttributePathError::EmptyPath));
        assert_eq!(AttributePath::parse("   "), Err(AttributePathError::EmptyPath));
        assert_eq!(AttributePath::parse("self"), Err(AttributePathError::MissingProperty));
        assert_eq!(AttributePath::parse("SaveButton"), Err(AttributePathError::MissingProperty));
        assert!(matches!(AttributePath::parse(".title"), Err(AttributePathError::InvalidTarget(_))));
        assert!(matches!(AttributePath::parse("self."), Err(AttributePathError::InvalidSegment(_))));
        assert!(matches!(AttributePath::parse("self..pressed"), Err(AttributePathError::InvalidSegment(_))));
        assert!(matches!(AttributePath::parse("self.children[]"), Err(AttributePathError::InvalidIndex(_))));
        assert!(matches!(AttributePath::parse("self.children[abc]"), Err(AttributePathError::InvalidIndex(_))));
        assert!(matches!(AttributePath::parse("self.children[-1]"), Err(AttributePathError::InvalidIndex(_))));
        assert!(matches!(AttributePath::parse("self.children[1"), Err(AttributePathError::InvalidSegment(_))));
        assert!(matches!(AttributePath::parse("self.children1]"), Err(AttributePathError::InvalidSegment(_))));
        assert!(matches!(AttributePath::parse("self.children[1][2]"), Err(AttributePathError::InvalidSegment(_))));
    }
}
