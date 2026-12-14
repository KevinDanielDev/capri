use capri_core::initialize;
use std::error::Error;
use std::fmt;
use std::fs::read_to_string;
use std::io::ErrorKind;
use std::str::SplitWhitespace;
use std::time::Duration;

#[derive(Debug)]
pub enum UptimeError {
    MissingField(&'static str),
    InvalidFormat(std::num::ParseFloatError),
    InvalidDuration(std::time::TryFromFloatSecsError),
    Io(std::io::Error),
}

impl fmt::Display for UptimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingField(field) => write!(f, "Missing required uptime field: {}", field),
            Self::InvalidFormat(_) => write!(f, "Failed to parse uptime data"),
            Self::InvalidDuration(_) => write!(f, "Invalid uptime duration"),
            Self::Io(_) => write!(f, "Failed to read uptime data"),
        }
    }
}

impl Error for UptimeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::MissingField(_) => None,
            Self::InvalidFormat(err) => Some(err),
            Self::InvalidDuration(err) => Some(err),
            Self::Io(err) => Some(err),
        }
    }
}

impl From<std::io::Error> for UptimeError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<std::num::ParseFloatError> for UptimeError {
    fn from(value: std::num::ParseFloatError) -> Self {
        Self::InvalidFormat(value)
    }
}

impl From<std::time::TryFromFloatSecsError> for UptimeError {
    fn from(value: std::time::TryFromFloatSecsError) -> Self {
        Self::InvalidDuration(value)
    }
}

#[derive(Debug)]
pub struct SystemUptime {
    uptime: Duration,
    idle_time: Duration,
}

impl SystemUptime {
    fn parse_uptime(uptime: &str) -> Result<Self, UptimeError> {
        let mut values: SplitWhitespace<'_> = uptime.split_whitespace();

        let uptime_seconds: f64 = values
            .next()
            .ok_or(UptimeError::MissingField("uptime"))?
            .parse::<f64>()?;

        let idle_seconds: f64 = values
            .next()
            .ok_or(UptimeError::MissingField("idle"))?
            .parse::<f64>()?;

        let uptime_seconds_duration: Duration = Duration::try_from_secs_f64(uptime_seconds)?;
        let idle_seconds_duration: Duration = Duration::try_from_secs_f64(idle_seconds)?;

        Ok(Self {
            uptime: uptime_seconds_duration,
            idle_time: idle_seconds_duration,
        })
    }

    pub fn read_uptime() -> Result<Self, UptimeError> {
        let uptime: String = read_to_string("/proc/uptime")?;

        Self::parse_uptime(&uptime)
    }

    pub fn uptime(&self) -> Duration {
        self.uptime
    }

    pub fn idle_time(&self) -> Duration {
        self.idle_time
    }
}

fn print_error_chain(error: &dyn Error) {
    eprintln!("Error: {}", error);

    let mut source: Option<&dyn Error> = error.source();

    while let Some(cause) = source {
        eprintln!("Caused by: {}", cause);
        source = cause.source();
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    initialize();

    let system_uptime: SystemUptime = SystemUptime::read_uptime()?;

    println!(
        "System uptime: {:?} seconds",
        system_uptime.uptime().as_secs()
    );
    println!(
        "CPU idle time: {:?} seconds",
        system_uptime.idle_time().as_secs()
    );

    // Test
    let error: UptimeError = UptimeError::Io(std::io::Error::new(
        ErrorKind::PermissionDenied,
        "Permission denied",
    ));

    print_error_chain(&error);

    Ok(())
}

// Tests
#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn parse_valid_uptime() -> Result<(), Box<dyn Error>> {
        let content: &str = "100.25 350.50";

        let result: SystemUptime = SystemUptime::parse_uptime(content)?;

        assert_eq!(result.uptime(), Duration::from_millis(100_250));
        assert_eq!(result.idle_time(), Duration::from_millis(350_500));

        Ok(())
    }

    #[test]
    fn parse_zero_uptime() -> Result<(), Box<dyn Error>> {
        let content: &str = "0.0 0.0";

        let result: SystemUptime = SystemUptime::parse_uptime(content)?;

        assert_eq!(result.uptime(), Duration::ZERO);
        assert_eq!(result.idle_time(), Duration::ZERO);

        Ok(())
    }

    #[test]
    fn parse_uptime_with_whitespace() -> Result<(), Box<dyn Error>> {
        let content: &str = "   100.25 350.50\n";

        let result: SystemUptime = SystemUptime::parse_uptime(content)?;

        assert_eq!(result.uptime(), Duration::from_millis(100_250));
        assert_eq!(result.idle_time(), Duration::from_millis(350_500));

        Ok(())
    }

    #[test]
    fn parse_empty_content() {
        let content: &str = "";

        let error: UptimeError = SystemUptime::parse_uptime(content).unwrap_err();

        assert!(matches!(error, UptimeError::MissingField("uptime")));
    }

    #[test]
    fn parse_missing_idle_time() {
        let content: &str = "100.25";

        let error: UptimeError = SystemUptime::parse_uptime(content).unwrap_err();

        assert!(matches!(error, UptimeError::MissingField("idle")));
    }

    #[test]
    fn parse_invalid_uptime() {
        let content: &str = "abc 100.25";

        let error: UptimeError = SystemUptime::parse_uptime(content).unwrap_err();

        assert!(matches!(error, UptimeError::InvalidFormat(_)));
    }

    #[test]
    fn parse_invalid_idle_time() {
        let content: &str = "100.25 abc";

        let error: UptimeError = SystemUptime::parse_uptime(content).unwrap_err();

        assert!(matches!(error, UptimeError::InvalidFormat(_)));
    }

    #[test]
    fn parse_negative_uptime() {
        let content: &str = "-100.25 350.50";

        let error: UptimeError = SystemUptime::parse_uptime(content).unwrap_err();

        assert!(matches!(error, UptimeError::InvalidDuration(_)));
    }

    #[test]
    fn parse_negative_idle_time() {
        let content: &str = "100.25 -350.50";

        let error: UptimeError = SystemUptime::parse_uptime(content).unwrap_err();

        assert!(matches!(error, UptimeError::InvalidDuration(_)));
    }

    #[test]
    fn parse_nan_uptime() {
        let content: &str = "NaN 350.50";

        let error: UptimeError = SystemUptime::parse_uptime(content).unwrap_err();

        assert!(matches!(error, UptimeError::InvalidDuration(_)));
    }

    #[test]
    fn parse_infinite_idle_time() {
        let content: &str = "100.25 inf";

        let error: UptimeError = SystemUptime::parse_uptime(content).unwrap_err();

        assert!(matches!(error, UptimeError::InvalidDuration(_)));
    }

    #[test]
    fn parse_overflowing_uptime() {
        let content: &str = "1e30 350.50";

        let error: UptimeError = SystemUptime::parse_uptime(content).unwrap_err();

        assert!(matches!(error, UptimeError::InvalidDuration(_)));
    }
}
