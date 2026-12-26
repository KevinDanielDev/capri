use std::{error::Error, fmt};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationErrorKind {
    PermissionDenied,
    Unavailable,
    Unsupported,
    MissingField,
    InvalidFormat,
    InvalidValue,
    Io,
    Timeout,
    LimitExceeded,
}

#[derive(Debug)]
pub struct ObservationIssue {
    kind: ObservationErrorKind,
    message: String,
    field: Option<String>,
    source: Option<Box<dyn Error + Send + Sync>>,
}

#[derive(Debug)]
pub struct ObservationIssues {
    errors: Vec<ObservationIssue>,
}

impl fmt::Display for ObservationIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(field) = &self.field {
            write!(f, "[{:?}] {} (field: {})", self.kind, self.message, field)
        } else {
            write!(f, "[{:?}] {}", self.kind, self.message)
        }
    }
}

impl Error for ObservationIssue {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source
            .as_deref()
            .map(|err| err as &(dyn Error + 'static))
    }
}

impl ObservationIssue {
    pub fn new(category: ObservationErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind: category,
            message: message.into(),
            field: None,
            source: None,
        }
    }

    pub fn with_field(mut self, field: impl Into<String>) -> Self {
        self.field = Some(field.into());
        self
    }

    pub fn with_source(mut self, source: impl Error + Send + Sync + 'static) -> Self {
        self.source = Some(source.into());
        self
    }

    pub fn kind(&self) -> ObservationErrorKind {
        self.kind
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn field(&self) -> Option<&str> {
        self.field.as_deref()
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use std::io::Error as IoError;

    #[test]
    fn creates_issue_with_required_fields() {
        let category: ObservationErrorKind = ObservationErrorKind::MissingField;
        let message: &str = "Missing required field";

        let error: ObservationIssue = ObservationIssue::new(category, message);

        assert_eq!(error.kind(), ObservationErrorKind::MissingField);
        assert_eq!(error.message(), message);
    }

    #[test]
    fn creates_issue_without_optional_fields() {
        let category: ObservationErrorKind = ObservationErrorKind::MissingField;
        let message: &str = "Missing required field";

        let error: ObservationIssue = ObservationIssue::new(category, message);

        assert!(error.field().is_none());
        assert!(error.source().is_none());
    }

    #[test]
    fn sets_affected_field() {
        let category: ObservationErrorKind = ObservationErrorKind::MissingField;
        let message: &str = "Missing required field";
        let field: &str = "uptime";

        let error: ObservationIssue = ObservationIssue::new(category, message).with_field(field);

        assert_eq!(error.field(), Some(field));
    }

    #[test]
    fn sets_underlying_error() {
        let category: ObservationErrorKind = ObservationErrorKind::PermissionDenied;
        let message: &str = "Permission denied";
        let source_message: &str = "Permission denied";
        let source: IoError = IoError::new(std::io::ErrorKind::PermissionDenied, source_message);

        let error: ObservationIssue = ObservationIssue::new(category, message).with_source(source);

        assert_eq!(
            error.source().map(|err| err.to_string()).as_deref(),
            Some(source_message)
        );
    }

    #[test]
    fn supports_builder_chaining() {
        let category: ObservationErrorKind = ObservationErrorKind::PermissionDenied;
        let field: &str = "path";
        let message: &str = "Permission denied";
        let source_message: &str = "Permission denied";
        let source: IoError = IoError::new(std::io::ErrorKind::PermissionDenied, source_message);

        let error: ObservationIssue = ObservationIssue::new(category, message)
            .with_field(field)
            .with_source(source);

        assert_eq!(error.kind(), ObservationErrorKind::PermissionDenied);
        assert_eq!(error.message(), message);
        assert_eq!(error.field(), Some(field));
        assert_eq!(
            error.source().map(|err| err.to_string()).as_deref(),
            Some(source_message)
        );
    }

    #[test]
    fn displays_issue_without_field() {
        let category: ObservationErrorKind = ObservationErrorKind::MissingField;
        let message: &str = "Missing required field";

        let error: ObservationIssue = ObservationIssue::new(category, message);

        assert_eq!(error.to_string(), "[MissingField] Missing required field");
    }

    #[test]
    fn displays_issue_with_field() {
        let category: ObservationErrorKind = ObservationErrorKind::MissingField;
        let field: &str = "uptime";
        let message: &str = "Missing required field";

        let error: ObservationIssue = ObservationIssue::new(category, message).with_field(field);

        assert_eq!(
            error.to_string(),
            "[MissingField] Missing required field (field: uptime)"
        );
    }

    #[test]
    fn preserves_underlying_error_type() {
        let category: ObservationErrorKind = ObservationErrorKind::PermissionDenied;
        let field: &str = "path";
        let message: &str = "Permission denied";
        let source_message: &str = "Permission denied";
        let source: IoError = IoError::new(std::io::ErrorKind::PermissionDenied, source_message);

        let error: ObservationIssue = ObservationIssue::new(category, message)
            .with_field(field)
            .with_source(source);

        let underlying_error: &dyn Error = error.source().expect("Expected an underlying error");

        let io_error = underlying_error
            .downcast_ref::<IoError>()
            .expect("Expected an underlying IoError");

        assert_eq!(io_error.kind(), std::io::ErrorKind::PermissionDenied);
    }
}
