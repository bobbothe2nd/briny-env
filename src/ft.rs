//! Feature-based build-time utilities.

use std::{env::var_os, ffi::OsStr};

use crate::err::CargoError;

/// Requires that the provided features are mutually exclusive. If not, error with message `err`.
///
/// # Examples
///
/// ```no_run
/// # use briny_env::ft::*;
/// mutex_features(["foo", "bar", "baz"], "insert err msg here");
/// mutex_features(&["foo", "bar", "baz"], "insert err msg here");
/// mutex_features([Feature::new("foo"), Feature::new("bar"), Feature::new("baz")], "insert err msg here");
/// ```
pub fn mutex_features<I, F>(fts: I, err: &str) -> CargoError
where
    I: IntoIterator<Item = F>,
    Feature: From<F>,
{
    if ftcnt(fts) > 1 {
        CargoError::error(err)
    } else {
        CargoError::success()
    }
}

/// Requires that exactly one of the provided features are enabled. If not, error with message `err`.
///
/// # Examples
///
/// ```no_run
/// # use briny_env::ft::*;
/// mece_features(["foo", "bar", "baz"], "insert err msg here");
/// mece_features(&["foo", "bar", "baz"], "insert err msg here");
/// mece_features([Feature::new("foo"), Feature::new("bar"), Feature::new("baz")], "insert err msg here");
/// ```
pub fn mece_features<I, F>(fts: I, err: &str) -> CargoError
where
    I: IntoIterator<Item = F>,
    Feature: From<F>,
{
    if ftcnt(fts) != 1 {
        CargoError::error(err)
    } else {
        CargoError::success()
    }
}

/// Requires that either all or none of the provided features are enabled. If not, error with message `err`.
///
/// # Examples
///
/// ```no_run
/// # use briny_env::ft::*;
/// aon_features(["foo", "bar", "baz"], "insert err msg here");
/// aon_features(&["foo", "bar", "baz"], "insert err msg here");
/// aon_features([Feature::new("foo"), Feature::new("bar"), Feature::new("baz")], "insert err msg here");
/// ```
pub fn aon_features<I, F>(fts: I, err: &str) -> CargoError
where
    I: IntoIterator<Item = F>,
    Feature: From<F>,
{
    let mut total = 0;
    let mut enabled = 0;

    for ft in fts {
        total += 1;
        enabled += Feature::from(ft).is_enabled() as usize;
    }

    if enabled != 0 && enabled != total {
        CargoError::error(err)
    } else {
        CargoError::success()
    }
}

/// Requires that at least one of the provided features are enabled. If not, error with message `err`.
///
/// # Examples
///
/// ```no_run
/// # use briny_env::ft::*;
/// ce_features(["foo", "bar", "baz"], "insert err msg here");
/// ce_features(&["foo", "bar", "baz"], "insert err msg here");
/// ce_features([Feature::new("foo"), Feature::new("bar"), Feature::new("baz")], "insert err msg here");
/// ```
pub fn ce_features<I, F>(fts: I, err: &str) -> CargoError
where
    I: IntoIterator<Item = F>,
    Feature: From<F>,
{
    for ft in fts {
        if Feature::from(ft).is_enabled() {
            return CargoError::success();
        }
    }

    CargoError::error(err)
}

/// Requires that if `ft` is enabled, all features in `req` are enabled too.
///
/// # Examples
///
/// ```no_run
/// # use briny_env::ft::*;
/// require_all("foo", ["bar", "baz"], "insert err msg here");
/// require_all(Feature::new("foo"), &["bar", "baz"], "insert err msg here");
/// require_all("foo", [Feature::new("bar"), Feature::new("baz")], "insert err msg here");
/// ```
pub fn require_all<I, F1, F2>(ft: F2, req: I, err: &str) -> CargoError
where
    I: IntoIterator<Item = F1>,
    Feature: From<F1> + From<F2>,
{
    if Feature::from(ft).is_enabled() && req.into_iter().any(|ft| Feature::from(ft).is_disabled()) {
        CargoError::error(err)
    } else {
        CargoError::success()
    }
}

/// Requires that if `ft` is enabled, at least 1 of the features in `req` are enabled too.
///
/// # Examples
///
/// ```no_run
/// # use briny_env::ft::*;
/// require_any("foo", ["bar", "baz"], "insert err msg here");
/// require_any(Feature::new("foo"), &["bar", "baz"], "insert err msg here");
/// require_any("foo", [Feature::new("bar"), Feature::new("baz")], "insert err msg here");
/// ```
pub fn require_any<I, F1, F2>(ft: F2, req: I, err: &str) -> CargoError
where
    I: IntoIterator<Item = F1>,
    Feature: From<F1> + From<F2>,
{
    if Feature::from(ft).is_enabled() && !req.into_iter().any(|ft| Feature::from(ft).is_enabled()) {
        CargoError::error(err)
    } else {
        CargoError::success()
    }
}

/// Requires that if `ft` is enabled, none of the features in `forbidden` are enabled too.
///
/// # Examples
///
/// ```no_run
/// # use briny_env::ft::*;
/// forbid("foo", ["bar", "baz"], "insert err msg here");
/// forbid(Feature::new("foo"), &["bar", "baz"], "insert err msg here");
/// forbid("foo", [Feature::new("bar"), Feature::new("baz")], "insert err msg here");
/// ```
pub fn forbid<I, F1, F2>(ft: F2, forbidden: I, err: &str) -> CargoError
where
    I: IntoIterator<Item = F1>,
    Feature: From<F1> + From<F2>,
{
    if Feature::from(ft).is_enabled() && forbidden.into_iter().any(|ft| Feature::from(ft).is_enabled()) {
        CargoError::error(err)
    } else {
        CargoError::success()
    }
}

fn ftcnt<I, F>(fts: I) -> usize
where
    I: IntoIterator<Item = F>,
    Feature: From<F>,
{
    fts.into_iter()
        .filter_map(|ft| Feature::from(ft).is_enabled().then_some(()))
        .count()
}

/// Opaque cargo feature for build-time management.
pub struct Feature(Box<str>);

impl Feature {
    /// Creates a new opaque feature from it's name
    ///
    /// # Examples
    ///
    /// Given config:
    ///
    /// ```toml
    /// [features]
    /// this = []
    /// that = []
    /// ```
    ///
    /// you can create feature types like so:
    ///
    /// ```rust
    /// # use briny_env::ft::*;
    /// let this = Feature::new("this");
    /// let that = Feature::new("that");
    /// ```
    pub fn new<S: AsRef<str> + ?Sized>(ft: &S) -> Self {
        let ft = ft.as_ref();

        let mut name = String::with_capacity(14 + ft.len());
        name.push_str("CARGO_FEATURE_");

        for c in ft.chars() {
            match c {
                '_' | '-' => name.push('_'),
                c => name.push(c.to_ascii_uppercase()),
            }
        }

        Self(name.into_boxed_str())
    }

    /// Checks if the cargo feature is enabled.
    ///
    /// # Examples
    ///
    /// Given config:
    ///
    /// ```toml
    /// [features]
    /// this = []
    /// that = []
    /// ```
    ///
    /// With `this` enabled:
    ///
    /// ```no_run
    /// # use briny_env::ft::*;
    /// assert!(Feature::new("this").is_enabled());
    /// assert!(!Feature::new("that").is_enabled());
    /// ```
    pub fn is_enabled(&self) -> bool {
        var_os(OsStr::new(&*self.0)).is_some()
    }

    /// Checks if the cargo feature is enabled.
    ///
    /// # Examples
    ///
    /// Given config:
    ///
    /// ```toml
    /// [features]
    /// this = []
    /// that = []
    /// ```
    ///
    /// With `that` enabled:
    ///
    /// ```no_run
    /// # use briny_env::ft::*;
    /// assert!(Feature::new("this").is_disabled());
    /// assert!(!Feature::new("that").is_disabled());
    /// ```
    pub fn is_disabled(&self) -> bool {
        var_os(OsStr::new(&*self.0)).is_none()
    }
}

impl<S: AsRef<str>> From<S> for Feature {
    fn from(val: S) -> Self {
        Feature::new(&val)
    }
}
