use crate::core::model::DeviceBinding;

pub(super) enum ValidationOutcome {
    Desk(DeviceBinding),
    Rejected,
    ValidationFailed,
}

pub(super) struct ValidationResult {
    pub(super) address: String,
    pub(super) outcome: ValidationOutcome,
}
