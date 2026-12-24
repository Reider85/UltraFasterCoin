// @generated from design/tokens.toml by build.rs; do not edit by hand.
//! Сгенерированные дизайн-токены UFC (egui/Rust). Источник — design/tokens.toml.

/// Цветовые токены темы.
#[derive(Debug, Clone, Copy)]
pub struct ColorTokens {
    /// Цвет `accent`.
    pub accent: &'static str,
    /// Цвет `bg`.
    pub bg: &'static str,
    /// Цвет `border`.
    pub border: &'static str,
    /// Цвет `error`.
    pub error: &'static str,
    /// Цвет `focus-ring`.
    pub focus_ring: &'static str,
    /// Цвет `primary`.
    pub primary: &'static str,
    /// Цвет `secondary`.
    pub secondary: &'static str,
    /// Цвет `success`.
    pub success: &'static str,
    /// Цвет `surface`.
    pub surface: &'static str,
    /// Цвет `surface-muted`.
    pub surface_muted: &'static str,
    /// Цвет `text-primary`.
    pub text_primary: &'static str,
    /// Цвет `text-secondary`.
    pub text_secondary: &'static str,
    /// Цвет `warn`.
    pub warn: &'static str,
}

/// Тёмная тема (основная, консоль валидатора).
pub const DARK: ColorTokens = ColorTokens {
    accent: "#22d3ee",
    bg: "#0b0f14",
    border: "#2b3543",
    error: "#ff6b6b",
    focus_ring: "#7aa2ff",
    primary: "#4f8cff",
    secondary: "#8b5cf6",
    success: "#34d399",
    surface: "#151b23",
    surface_muted: "#1c2430",
    text_primary: "#f3f6fb",
    text_secondary: "#a7b2c4",
    warn: "#f5b544",
};

/// Светлая тема (вторичная).
pub const LIGHT: ColorTokens = ColorTokens {
    accent: "#0891b2",
    bg: "#f7f9fc",
    border: "#d1d9e6",
    error: "#dc2626",
    focus_ring: "#1d4ed8",
    primary: "#2563eb",
    secondary: "#7c3aed",
    success: "#15803d",
    surface: "#ffffff",
    surface_muted: "#f8fafc",
    text_primary: "#111827",
    text_secondary: "#4b5563",
    warn: "#b45309",
};

/// Отступы (базовая сетка 4px), px.
pub mod spacing {
    /// `lg`.
    pub const LG: u32 = 24;
    /// `md`.
    pub const MD: u32 = 16;
    /// `sm`.
    pub const SM: u32 = 8;
    /// `xl`.
    pub const XL: u32 = 32;
    /// `xs`.
    pub const XS: u32 = 4;
}

/// Типографика.
pub mod typography {
    /// Семейство шрифтов.
    pub const FONT_FAMILY: &str = "Inter, system-ui, -apple-system, 'Segoe UI', sans-serif";

    /// Размеры шрифта, px.
    pub mod sizes {
        /// `lg`.
        pub const LG: u32 = 20;
        /// `md`.
        pub const MD: u32 = 16;
        /// `sm`.
        pub const SM: u32 = 14;
        /// `xl`.
        pub const XL: u32 = 28;
        /// `xs`.
        pub const XS: u32 = 12;
    }

    /// Насыщенности шрифта.
    pub mod weights {
        /// `medium`.
        pub const MEDIUM: u32 = 500;
        /// `regular`.
        pub const REGULAR: u32 = 400;
        /// `semibold`.
        pub const SEMIBOLD: u32 = 600;
    }

    /// Межстрочный интервал.
    pub mod line_height {
        /// `normal`.
        pub const NORMAL: f32 = 1.5;
        /// `tight`.
        pub const TIGHT: f32 = 1.2;
    }
}

/// Радиусы скругления, px.
pub mod radius {
    /// `lg`.
    pub const LG: u32 = 12;
    /// `md`.
    pub const MD: u32 = 8;
    /// `sm`.
    pub const SM: u32 = 4;
}

/// Тени (CSS box-shadow).
pub mod shadow {
    /// `md`.
    pub const MD: &str = "0 4px 12px rgba(0, 0, 0, 0.45)";
    /// `sm`.
    pub const SM: &str = "0 1px 2px rgba(0, 0, 0, 0.35)";
}

/// Длительности transition, мс.
pub mod motion {
    /// `fast`.
    pub const FAST: u32 = 120;
    /// `normal`.
    pub const NORMAL: u32 = 200;
    /// `slow`.
    pub const SLOW: u32 = 320;
}

/// Канонический список путей токенов (для тестов паритета).
pub const TOKEN_PATHS: &[&str] = &[
    "color.accent",
    "color.bg",
    "color.border",
    "color.error",
    "color.focus-ring",
    "color.primary",
    "color.secondary",
    "color.success",
    "color.surface",
    "color.surface-muted",
    "color.text-primary",
    "color.text-secondary",
    "color.warn",
    "motion.fast",
    "motion.normal",
    "motion.slow",
    "radius.lg",
    "radius.md",
    "radius.sm",
    "shadow.md",
    "shadow.sm",
    "spacing.lg",
    "spacing.md",
    "spacing.sm",
    "spacing.xl",
    "spacing.xs",
    "typography.font-family",
    "typography.line-height.normal",
    "typography.line-height.tight",
    "typography.sizes.lg",
    "typography.sizes.md",
    "typography.sizes.sm",
    "typography.sizes.xl",
    "typography.sizes.xs",
    "typography.weights.medium",
    "typography.weights.regular",
    "typography.weights.semibold",
];
