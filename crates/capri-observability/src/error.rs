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

impl ObservationIssues {
    pub fn new(error: ObservationIssue) -> Self {
        let errors: Vec<ObservationIssue> = vec![error];
        Self { errors }
    }

    pub fn add(&mut self, error: ObservationIssue) {
        self.errors.push(error);
    }

    pub fn errors(&self) -> &[ObservationIssue] {
        &self.errors
    }

    pub fn error_count(&self) -> usize {
        self.errors.len()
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

    #[test]
    fn creates_collection_with_initial_issue() {
        let category: ObservationErrorKind = ObservationErrorKind::MissingField;
        let message: &str = "Missing required field";

        let error: ObservationIssue = ObservationIssue::new(category, message);

        let errors: ObservationIssues = ObservationIssues::new(error);
        let error_kind: Option<ObservationErrorKind> = errors.errors().first().map(|f| f.kind());

        assert_eq!(errors.error_count(), 1);
        assert_eq!(error_kind, Some(ObservationErrorKind::MissingField));
    }

    #[test]
    fn adds_additional_issue() {
        let missing_field_error: ObservationIssue =
            ObservationIssue::new(ObservationErrorKind::MissingField, "Missing required field");

        let permission_denied_error: ObservationIssue =
            ObservationIssue::new(ObservationErrorKind::PermissionDenied, "Permission Denied");

        let mut errors: ObservationIssues = ObservationIssues::new(missing_field_error);
        errors.add(permission_denied_error);

        let missing_field_kind: Option<ObservationErrorKind> =
            errors.errors().first().map(|f| f.kind());
        let permission_denied_kind: Option<ObservationErrorKind> =
            errors.errors().get(1).map(|f| f.kind());

        assert_eq!(errors.error_count(), 2);
        assert_eq!(missing_field_kind, Some(ObservationErrorKind::MissingField));
        assert_eq!(
            permission_denied_kind,
            Some(ObservationErrorKind::PermissionDenied)
        );
    }

    #[test]
    fn preserves_issue_order() {
        let missing_field_error: ObservationIssue =
            ObservationIssue::new(ObservationErrorKind::MissingField, "Missing required field");

        let permission_denied_error: ObservationIssue =
            ObservationIssue::new(ObservationErrorKind::PermissionDenied, "Permission Denied");

        let invalid_format_error: ObservationIssue =
            ObservationIssue::new(ObservationErrorKind::InvalidFormat, "Invalid Format")
                .with_field("u32");

        let mut errors: ObservationIssues = ObservationIssues::new(missing_field_error);
        errors.add(permission_denied_error);
        errors.add(invalid_format_error);

        let missing_field_kind: Option<ObservationErrorKind> =
            errors.errors().first().map(|f| f.kind());
        let permission_denied_message: Option<&str> = errors.errors().get(1).map(|f| f.message());
        let invalid_format_field: Option<&str> = errors.errors().get(2).and_then(|f| f.field());

        assert_eq!(errors.error_count(), 3);
        assert_eq!(missing_field_kind, Some(ObservationErrorKind::MissingField));
        assert_eq!(permission_denied_message, Some("Permission Denied"));
        assert_eq!(invalid_format_field, Some("u32"));
    }

    #[test]
    fn returns_total_issue_count() {
        let missing_field_error: ObservationIssue =
            ObservationIssue::new(ObservationErrorKind::MissingField, "Missing required field");

        let permission_denied_error: ObservationIssue =
            ObservationIssue::new(ObservationErrorKind::PermissionDenied, "Permission Denied");

        let invalid_format_error: ObservationIssue =
            ObservationIssue::new(ObservationErrorKind::InvalidFormat, "Invalid Format");

        let mut errors: ObservationIssues = ObservationIssues::new(missing_field_error);
        assert_eq!(errors.error_count(), 1);

        errors.add(permission_denied_error);
        assert_eq!(errors.error_count(), 2);

        errors.add(invalid_format_error);
        assert_eq!(errors.error_count(), 3);
    }

    #[test]
    fn allows_immutable_access_to_issues() {
        let missing_field_error: ObservationIssue =
            ObservationIssue::new(ObservationErrorKind::MissingField, "Missing required field");

        let errors: ObservationIssues = ObservationIssues::new(missing_field_error);
        let missing_field_kind: Option<ObservationErrorKind> =
            errors.errors().first().map(|f| f.kind());

        assert_eq!(errors.error_count(), 1);
        assert_eq!(missing_field_kind, Some(ObservationErrorKind::MissingField));
    }
}
