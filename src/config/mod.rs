//! Mirrors `yoga/config/Config.{h,cpp}`.

use std::cell::RefCell;
use std::rc::Rc;

use crate::enums::{Errata, ExperimentalFeature, LogLevel, EXPERIMENTAL_FEATURE_COUNT};

/// Mirrors upstream `YGLogger` / yoga-ts `LogFunction`.
pub type LogFn = dyn Fn(&Config, LogLevel, &str);

/// Mirrors upstream `YGCloneNodeFunc` / yoga-ts `CloneNodeFunc`. Returns
/// `Some(replacement)` to substitute a different node for the old child,
/// or `None` to fall back to the default deep clone.
pub type CloneNodeFn = dyn Fn(&crate::node::NodeRef, &crate::node::NodeRef, usize)
    -> Option<crate::node::NodeRef>;

#[derive(Clone)]
pub struct Config {
    use_web_defaults: bool,
    version: u32,
    experimental_features: [bool; EXPERIMENTAL_FEATURE_COUNT],
    errata: Errata,
    point_scale_factor: f32,
    logger: Option<Rc<LogFn>>,
    clone_node_callback: Option<Rc<CloneNodeFn>>,
    context: usize,
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("use_web_defaults", &self.use_web_defaults)
            .field("version", &self.version)
            .field("errata", &self.errata)
            .field("point_scale_factor", &self.point_scale_factor)
            .field("has_logger", &self.logger.is_some())
            .field("has_clone_callback", &self.clone_node_callback.is_some())
            .finish()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            use_web_defaults: false,
            version: 0,
            experimental_features: [false; EXPERIMENTAL_FEATURE_COUNT],
            errata: Errata::NONE,
            point_scale_factor: 1.0,
            logger: None,
            clone_node_callback: None,
            context: 0,
        }
    }
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_use_web_defaults(&mut self, use_web_defaults: bool) {
        self.use_web_defaults = use_web_defaults;
    }
    pub fn use_web_defaults(&self) -> bool { self.use_web_defaults }

    pub fn set_experimental_feature_enabled(&mut self, feature: ExperimentalFeature, enabled: bool) {
        let idx = feature as usize;
        if self.experimental_features[idx] != enabled {
            self.experimental_features[idx] = enabled;
            self.version = self.version.wrapping_add(1);
        }
    }
    pub fn is_experimental_feature_enabled(&self, feature: ExperimentalFeature) -> bool {
        self.experimental_features[feature as usize]
    }

    pub fn set_errata(&mut self, errata: Errata) {
        if self.errata != errata {
            self.errata = errata;
            self.version = self.version.wrapping_add(1);
        }
    }
    pub fn add_errata(&mut self, errata: Errata) {
        if !self.has_errata(errata) {
            self.errata = self.errata | errata;
            self.version = self.version.wrapping_add(1);
        }
    }
    pub fn remove_errata(&mut self, errata: Errata) {
        if self.has_errata(errata) {
            self.errata = self.errata & !errata;
            self.version = self.version.wrapping_add(1);
        }
    }
    pub fn errata(&self) -> Errata { self.errata }
    pub fn has_errata(&self, errata: Errata) -> bool {
        (self.errata & errata) != Errata::NONE
    }

    pub fn set_point_scale_factor(&mut self, point_scale_factor: f32) {
        // Mirrors `YGConfigSetPointScaleFactor`: zero is allowed (disables
        // pixel rounding), negatives panic after logging at Error level. The
        // value is left untouched on panic.
        if point_scale_factor < 0.0 {
            self.log(LogLevel::Error, "Scale factor should not be less than zero");
            panic!("Yoga: setPointScaleFactor({}) — value must be >= 0", point_scale_factor);
        }
        if self.point_scale_factor != point_scale_factor {
            self.point_scale_factor = point_scale_factor;
            self.version = self.version.wrapping_add(1);
        }
    }
    pub fn point_scale_factor(&self) -> f32 { self.point_scale_factor }

    pub fn version(&self) -> u32 { self.version }

    // ---- logger ----
    pub fn set_logger<F: Fn(&Config, LogLevel, &str) + 'static>(&mut self, f: F) {
        self.logger = Some(Rc::new(f));
    }
    pub fn clear_logger(&mut self) {
        self.logger = None;
    }
    pub fn has_logger(&self) -> bool { self.logger.is_some() }
    pub fn log(&self, level: LogLevel, message: &str) {
        if let Some(l) = self.logger.clone() {
            l(self, level, message);
        }
    }

    // ---- clone-node callback ----
    pub fn set_clone_node_callback<F>(&mut self, f: F)
    where
        F: Fn(&crate::node::NodeRef, &crate::node::NodeRef, usize) -> Option<crate::node::NodeRef> + 'static,
    {
        self.clone_node_callback = Some(Rc::new(f));
    }
    pub fn clear_clone_node_callback(&mut self) {
        self.clone_node_callback = None;
    }
    pub fn has_clone_node_callback(&self) -> bool {
        self.clone_node_callback.is_some()
    }
    pub fn clone_node_callback(&self) -> Option<Rc<CloneNodeFn>> {
        self.clone_node_callback.clone()
    }

    /// Mirrors upstream `Config::cloneNode`. Consults the user callback;
    /// when the callback returns `None` (or no callback is registered),
    /// falls back to `NodeRef::clone_node`.
    pub fn clone_node(
        &self,
        old: &crate::node::NodeRef,
        owner: &crate::node::NodeRef,
        child_index: usize,
    ) -> crate::node::NodeRef {
        if let Some(cb) = self.clone_node_callback.clone() {
            if let Some(replacement) = cb(old, owner, child_index) {
                return replacement;
            }
        }
        old.clone_node()
    }

    // ---- context ----
    pub fn set_context(&mut self, ctx: usize) { self.context = ctx; }
    pub fn context(&self) -> usize { self.context }
}

pub fn config_update_invalidates_layout(old: &Config, new: &Config) -> bool {
    old.errata != new.errata
        || old.experimental_features != new.experimental_features
        || old.point_scale_factor != new.point_scale_factor
        || old.use_web_defaults != new.use_web_defaults
}

/// Reference-counted shared configuration handle.
pub type ConfigRef = Rc<RefCell<Config>>;

pub fn new_config() -> ConfigRef {
    Rc::new(RefCell::new(Config::new()))
}

thread_local! {
    static DEFAULT_CONFIG: ConfigRef = Rc::new(RefCell::new(Config::new()));
}

pub fn default_config() -> ConfigRef {
    DEFAULT_CONFIG.with(|c| c.clone())
}
