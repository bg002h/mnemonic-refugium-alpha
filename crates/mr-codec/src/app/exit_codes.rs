/// The verb succeeded.
pub const SUCCESS: u8 = 0;

/// A refusal or any error other than a usage error.
pub const FAILURE: u8 = 1;

/// A usage error: clap's own errors and bad argument values.
pub const USAGE: u8 = 2;

/// `repair`: nothing needed correcting.
pub const REPAIR_CLEAN: u8 = 0;

/// `repair`: at least one substitution was corrected.
pub const REPAIR_CORRECTED: u8 = 5;

/// `repair`: a string could not be corrected (the whole call fails).
pub const REPAIR_FAILED: u8 = 2;
