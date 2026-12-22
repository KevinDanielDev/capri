use std::time::{Duration, SystemTime};

#[derive(Debug, Copy, Clone)]
pub enum ObservationKind {
    Instantaneous,
    Cumulative,
    Sampled { interval: Duration },
    Historical { from: SystemTime, to: SystemTime },
}

#[derive(Debug)]
pub struct ObservationMetadata {
    sources: Vec<String>,
    observed_at: SystemTime,
    collection_duration: Duration,
    kind: ObservationKind,
}

impl ObservationMetadata {
    pub fn new(
        sources: Vec<String>,
        observed_at: SystemTime,
        collection_duration: Duration,
        kind: ObservationKind,
    ) -> Self {
        Self {
            sources,
            observed_at,
            collection_duration,
            kind,
        }
    }

    pub fn sources(&self) -> &[String] {
        &self.sources
    }

    pub fn observed_at(&self) -> &SystemTime {
        &self.observed_at
    }

    pub fn collection_duration(&self) -> &Duration {
        &self.collection_duration
    }

    pub fn kind(&self) -> ObservationKind {
        self.kind
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_metadata_fields() {
        let sources: Vec<String> = vec![String::from("/proc/uptime")];

        let observed_at: SystemTime = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);

        let collection_duration: Duration = Duration::from_millis(10);

        let metadata: ObservationMetadata = ObservationMetadata::new(
            sources,
            observed_at,
            collection_duration,
            ObservationKind::Cumulative,
        );

        assert_eq!(metadata.sources(), &["/proc/uptime"]);
        assert_eq!(metadata.observed_at(), &observed_at);
        assert_eq!(metadata.collection_duration(), &collection_duration);
        assert!(matches!(metadata.kind(), ObservationKind::Cumulative));
    }

    #[test]
    fn preserves_multiple_sources() {
        let sources: Vec<String> = vec![
            String::from("/proc/uptime"),
            String::from("/proc/meminfo"),
            String::from("/proc/vmstat"),
        ];

        let observed_at: SystemTime = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);

        let collection_duration: Duration = Duration::from_millis(10);

        let metadata: ObservationMetadata = ObservationMetadata::new(
            sources,
            observed_at,
            collection_duration,
            ObservationKind::Cumulative,
        );

        assert_eq!(
            metadata.sources(),
            &["/proc/uptime", "/proc/meminfo", "/proc/vmstat"]
        );
    }

    #[test]
    fn supports_instantaneous_kind() {
        let sources: Vec<String> = vec![String::from("/proc/uptime")];

        let observed_at: SystemTime = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);

        let collection_duration: Duration = Duration::from_millis(10);

        let metadata: ObservationMetadata = ObservationMetadata::new(
            sources,
            observed_at,
            collection_duration,
            ObservationKind::Instantaneous,
        );

        assert!(matches!(metadata.kind(), ObservationKind::Instantaneous));
    }

    #[test]
    fn preserves_sampled_interval() {
        let sources: Vec<String> = vec![String::from("/proc/uptime")];

        let observed_at: SystemTime = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);

        let collection_duration: Duration = Duration::from_millis(10);

        let interval: Duration = Duration::from_millis(10);

        let metadata: ObservationMetadata = ObservationMetadata::new(
            sources,
            observed_at,
            collection_duration,
            ObservationKind::Sampled { interval },
        );

        assert!(matches!(
            metadata.kind(),
            ObservationKind::Sampled { interval: value } if value == interval
        ));
    }

    #[test]
    fn preserves_historical_range() {
        let sources: Vec<String> = vec![String::from("/proc/uptime")];

        let observed_at: SystemTime = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);

        let collection_duration: Duration = Duration::from_millis(10);

        let expected_from: SystemTime = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);

        let expected_to: SystemTime = SystemTime::UNIX_EPOCH + Duration::from_secs(2000);

        let metadata: ObservationMetadata = ObservationMetadata::new(
            sources,
            observed_at,
            collection_duration,
            ObservationKind::Historical {
                from: expected_from,
                to: expected_to,
            },
        );

        assert!(matches!(
            metadata.kind(),
            ObservationKind::Historical { from: value_from, to: value_to } if value_from == expected_from && value_to == expected_to
        ));
    }
}
