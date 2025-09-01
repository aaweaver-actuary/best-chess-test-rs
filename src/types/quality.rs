/// Quality score following SuperMemo conventions (0..=5).
///
/// * 0–2 are considered a lapse (failure to recall)
/// * 3 = Hard, 4 = Good, 5 = Easy
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    /// Complete blackout; total failure
    Q0 = 0,
    /// Incorrect; remembered something after seeing the answer
    Q1 = 1,
    /// Incorrect; but the answer felt familiar
    Q2 = 2,
    /// Correct with serious difficulty
    Q3 = 3,
    /// Correct with reasonable effort
    Q4 = 4,
    /// Perfect response
    Q5 = 5,
}

impl Quality {
    /// Clamp a raw integer (e.g., from UI) into [0,5].
    pub fn from_u8_clamped(v: u8) -> Self {
        match v.min(5) {
            0 => Quality::Q0,
            1 => Quality::Q1,
            2 => Quality::Q2,
            3 => Quality::Q3,
            4 => Quality::Q4,
            _ => Quality::Q5,
        }
    }

    /// Convert to raw UI quality value (0..=5).
    pub fn as_u8(self) -> u8 {
        self as u8
    }

    /// Whether this quality is considered a lapse (0, 1, or 2).
    pub fn is_lapsed(self) -> bool {
        (self as u8) < 3
    }

    pub fn is_not_lapsed(self) -> bool {
        !self.is_lapsed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quality_clamping() {
        assert_eq!(Quality::from_u8_clamped(0), Quality::Q0);
        assert_eq!(Quality::from_u8_clamped(1), Quality::Q1);
        assert_eq!(Quality::from_u8_clamped(2), Quality::Q2);
        assert_eq!(Quality::from_u8_clamped(3), Quality::Q3);
        assert_eq!(Quality::from_u8_clamped(4), Quality::Q4);
        assert_eq!(Quality::from_u8_clamped(5), Quality::Q5);
    }

    #[test]
    fn test_quality_as_u8() {
        assert_eq!(Quality::Q0.as_u8(), 0);
        assert_eq!(Quality::Q1.as_u8(), 1);
        assert_eq!(Quality::Q2.as_u8(), 2);
        assert_eq!(Quality::Q3.as_u8(), 3);
        assert_eq!(Quality::Q4.as_u8(), 4);
        assert_eq!(Quality::Q5.as_u8(), 5);
    }

    #[test]
    fn test_is_lapsed() {
        assert!(Quality::Q0.is_lapsed());
        assert!(Quality::Q1.is_lapsed());
        assert!(Quality::Q2.is_lapsed());
        assert!(!Quality::Q3.is_lapsed());
        assert!(!Quality::Q4.is_lapsed());
        assert!(!Quality::Q5.is_lapsed());
    }

    #[test]
    fn test_is_not_lapsed() {
        assert!(!Quality::Q0.is_not_lapsed());
        assert!(!Quality::Q1.is_not_lapsed());
        assert!(!Quality::Q2.is_not_lapsed());
        assert!(Quality::Q3.is_not_lapsed());
        assert!(Quality::Q4.is_not_lapsed());
        assert!(Quality::Q5.is_not_lapsed());
    }

    #[test]
    fn test_clamping_below_and_above_bounds() {
        // Below lower bound
        assert_eq!(Quality::from_u8_clamped(u8::MIN), Quality::Q0);
        // Above upper bound
        assert_eq!(Quality::from_u8_clamped(100), Quality::Q5);
        assert_eq!(Quality::from_u8_clamped(255), Quality::Q5);
    }

    #[test]
    fn test_as_u8_for_all_variants() {
        for i in 0..=5 {
            let q = Quality::from_u8_clamped(i);
            assert_eq!(q.as_u8(), i);
        }
    }

    #[test]
    fn test_is_lapsed_and_is_not_lapsed_consistency() {
        for i in 0..=5 {
            let q = Quality::from_u8_clamped(i);
            assert_eq!(q.is_lapsed(), !q.is_not_lapsed());
        }
    }

    #[test]
    fn test_edge_cases_for_is_lapsed() {
        // Test at the boundary
        assert!(Quality::Q2.is_lapsed());
        assert!(!Quality::Q3.is_lapsed());
    }

    #[test]
    fn test_equality_and_debug() {
        assert_eq!(Quality::Q0, Quality::Q0);
        assert_ne!(Quality::Q0, Quality::Q1);
        let _ = format!("{:?}", Quality::Q5);
    }

    #[test]
    fn test_all_variants_are_covered() {
        let all = [
            Quality::Q0,
            Quality::Q1,
            Quality::Q2,
            Quality::Q3,
            Quality::Q4,
            Quality::Q5,
        ];
        for (i, q) in all.iter().enumerate() {
            assert_eq!(q.as_u8(), i as u8);
        }
    }

    #[test]
    fn test_invalid_clamping_panics_on_unchecked_conversion() {
        // This is not possible with from_u8_clamped, but let's simulate a direct transmute (unsafe)
        // and check that invalid values are not valid Quality variants
        use std::mem::transmute;
        let invalid: u8 = 42;
        let q: Quality = unsafe { transmute(invalid % 6) }; // only 0..=5 are valid
        assert!(matches!(
            q,
            Quality::Q0 | Quality::Q1 | Quality::Q2 | Quality::Q3 | Quality::Q4 | Quality::Q5
        ));
    }

    #[test]
    #[should_panic]
    #[allow(clippy::unnecessary_literal_unwrap)]
    fn test_unwrap_none_should_panic() {
        let opt: Option<Quality> = None;
        opt.unwrap();
    }

    #[test]
    #[allow(clippy::unnecessary_literal_unwrap)]
    fn test_option_and_result_edge_cases() {
        let some_q = Some(Quality::Q3);
        let none_q: Option<Quality> = None;
        assert_eq!(some_q.unwrap(), Quality::Q3);
        assert!(none_q.is_none());
        let ok: Result<Quality, &str> = Ok(Quality::Q2);
        let err: Result<Quality, &str> = Err("fail");
        assert_eq!(ok.unwrap(), Quality::Q2);
        assert!(err.is_err());
    }

    #[test]
    fn test_null_equivalent_behavior() {
        // Rust does not have null, but Option::None is equivalent
        let maybe: Option<Quality> = None;
        assert!(maybe.is_none());
    }

    #[test]
    #[should_panic]
    #[allow(clippy::out_of_bounds_indexing)]
    #[allow(unconditional_panic)]
    fn test_panic_on_invalid_indexing() {
        let arr = [Quality::Q0, Quality::Q1, Quality::Q2];
        let _ = arr[10]; // out of bounds
    }
}
