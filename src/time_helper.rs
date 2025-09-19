use std::sync::Arc;

use chrono::{NaiveDateTime, TimeZone, Utc};
use mockall::automock;

#[automock]
pub trait IntoTimerHelper {
    fn now(&self) -> NaiveDateTime;
}

pub enum TimerHelper {
    Directly,
    Mock,
}
impl IntoTimerHelper for TimerHelper {
    fn now(&self) -> NaiveDateTime {
        match self {
            Self::Directly => Utc::now().naive_utc(),
            Self::Mock => Utc
                .with_ymd_and_hms(1970, 1, 1, 0, 0, 0)
                .unwrap()
                .naive_utc(),
        }
    }
}

pub type IntoTimerHelperShared = Arc<dyn IntoTimerHelper + Send + Sync>;

impl TimerHelper {
    pub fn creation(&self) -> Arc<dyn IntoTimerHelper + Send + Sync> {
        match self {
            Self::Directly => Arc::new(Self::Directly),
            Self::Mock => Arc::new(Self::Mock),
        }
    }
}
