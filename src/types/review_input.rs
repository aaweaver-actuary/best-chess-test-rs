use crate::EpochDays;

pub struct ReviewInput {
    pub quality: u8,
    pub today_day: EpochDays,
    pub elapsed_days: Option<EpochDays>,
    pub response_time_ms: Option<u32>,
}
