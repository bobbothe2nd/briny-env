//! Basic build-time Cargo error handling.

/// Represents a possible build-time error.
#[derive(Default)]
pub struct CargoError {
    err: Vec<Box<str>>,
}

impl CargoError {
    /// Creates an successful value.
    pub const fn success() -> Self {
        Self {
            err: Vec::new(),
        }
    }

    /// Creates an errorful value.
    pub fn error(msg: &str) -> Self {
        Self {
            err: vec![msg.into()],
        }
    }

    /// Emits all accumulated errors immediately.
    pub fn emit(mut self) -> Self {
        for err in self.err.drain(..) {
            println!("cargo::error={}", err);
        }
        self
    }

    /// Suppresses all accumulated errors.
    pub fn ignore(mut self) -> Self {
        self.err = Vec::new();
        self
    }

    /// Aggregates errors from `other` into `self`.
    pub fn aggregate(mut self, mut other: Self) -> Self {
        self.err.append(&mut other.err);
        self
    }

    /// Checks if the value is errorful.
    #[inline]
    pub const fn is_err(&self) -> bool {
        !self.err.is_empty()
    }

    /// Checks if the value is successful.
    #[inline]
    pub const fn is_ok(&self) -> bool {
        self.err.is_empty()
    }
}

impl FromIterator<CargoError> for CargoError {
    fn from_iter<T: IntoIterator<Item = CargoError>>(iter: T) -> Self {
        let mut res = Self::success();

        for error in iter {
            res = res.aggregate(error);
        }

        res
    }
}

impl Extend<CargoError> for CargoError {
    fn extend<I: IntoIterator<Item = CargoError>>(&mut self, iter: I) {
        for mut error in iter {
            self.err.append(&mut error.err);
        }
    }
}

impl Drop for CargoError {
    fn drop(&mut self) {
        for err in &self.err {
            println!("cargo::error={}", err);
        }
    }
}
