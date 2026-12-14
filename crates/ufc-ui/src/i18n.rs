// @generated from i18n/<locale>.toml by build.rs; do not edit by hand.
//! Сгенерированные ключи i18n UFC (en/ru/zh). Источник — `i18n/<locale>.toml`.

/// Язык интерфейса.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Locale {
    /// Английский (по умолчанию).
    #[default]
    En,
    /// Русский.
    Ru,
    /// Китайский.
    Zh,
}

impl Locale {
    /// Все поддерживаемые локали.
    pub const ALL: &[Locale] = &[Locale::En, Locale::Ru, Locale::Zh];

    /// Код локали (`en`/`ru`/`zh`).
    pub const fn code(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Ru => "ru",
            Locale::Zh => "zh",
        }
    }
}

/// Типизированный ключ перевода (`screen.section.element`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// `agent.activity`.
    AgentActivity,
    /// `agent.title`.
    AgentTitle,
    /// `app.stage0`.
    AppStage0,
    /// `app.title`.
    AppTitle,
    /// `common.cancel`.
    CommonCancel,
    /// `common.error`.
    CommonError,
    /// `common.loading`.
    CommonLoading,
    /// `common.ok`.
    CommonOk,
    /// `common.retry`.
    CommonRetry,
    /// `common.stage-note`.
    CommonStageNote,
    /// `common.unavailable`.
    CommonUnavailable,
    /// `dashboard.certificates`.
    DashboardCertificates,
    /// `dashboard.committee`.
    DashboardCommittee,
    /// `dashboard.rounds`.
    DashboardRounds,
    /// `dashboard.status`.
    DashboardStatus,
    /// `dashboard.title`.
    DashboardTitle,
    /// `explorer.batches`.
    ExplorerBatches,
    /// `explorer.certificates`.
    ExplorerCertificates,
    /// `explorer.channels`.
    ExplorerChannels,
    /// `explorer.round-detail`.
    ExplorerRoundDetail,
    /// `explorer.rounds`.
    ExplorerRounds,
    /// `explorer.shards`.
    ExplorerShards,
    /// `explorer.title`.
    ExplorerTitle,
    /// `explorer.transaction`.
    ExplorerTransaction,
    /// `explorer.transaction-detail`.
    ExplorerTransactionDetail,
    /// `nav.agent`.
    NavAgent,
    /// `nav.dashboard`.
    NavDashboard,
    /// `nav.explorer`.
    NavExplorer,
    /// `nav.home`.
    NavHome,
    /// `nav.settings`.
    NavSettings,
    /// `nav.wallet`.
    NavWallet,
    /// `settings.language`.
    SettingsLanguage,
    /// `settings.theme`.
    SettingsTheme,
    /// `settings.theme-dark`.
    SettingsThemeDark,
    /// `settings.theme-light`.
    SettingsThemeLight,
    /// `settings.title`.
    SettingsTitle,
    /// `wallet.address`.
    WalletAddress,
    /// `wallet.balance`.
    WalletBalance,
    /// `wallet.history`.
    WalletHistory,
    /// `wallet.receive`.
    WalletReceive,
    /// `wallet.send`.
    WalletSend,
    /// `wallet.title`.
    WalletTitle,
}

impl Key {
    /// Все ключи в лексикографическом порядке.
    pub const ALL: &[Key] = &[
        Key::AgentActivity,
        Key::AgentTitle,
        Key::AppStage0,
        Key::AppTitle,
        Key::CommonCancel,
        Key::CommonError,
        Key::CommonLoading,
        Key::CommonOk,
        Key::CommonRetry,
        Key::CommonStageNote,
        Key::CommonUnavailable,
        Key::DashboardCertificates,
        Key::DashboardCommittee,
        Key::DashboardRounds,
        Key::DashboardStatus,
        Key::DashboardTitle,
        Key::ExplorerBatches,
        Key::ExplorerCertificates,
        Key::ExplorerChannels,
        Key::ExplorerRoundDetail,
        Key::ExplorerRounds,
        Key::ExplorerShards,
        Key::ExplorerTitle,
        Key::ExplorerTransaction,
        Key::ExplorerTransactionDetail,
        Key::NavAgent,
        Key::NavDashboard,
        Key::NavExplorer,
        Key::NavHome,
        Key::NavSettings,
        Key::NavWallet,
        Key::SettingsLanguage,
        Key::SettingsTheme,
        Key::SettingsThemeDark,
        Key::SettingsThemeLight,
        Key::SettingsTitle,
        Key::WalletAddress,
        Key::WalletBalance,
        Key::WalletHistory,
        Key::WalletReceive,
        Key::WalletSend,
        Key::WalletTitle,
    ];

    /// Канонический путь ключа.
    pub const fn path(self) -> &'static str {
        match self {
            Key::AgentActivity => "agent.activity",
            Key::AgentTitle => "agent.title",
            Key::AppStage0 => "app.stage0",
            Key::AppTitle => "app.title",
            Key::CommonCancel => "common.cancel",
            Key::CommonError => "common.error",
            Key::CommonLoading => "common.loading",
            Key::CommonOk => "common.ok",
            Key::CommonRetry => "common.retry",
            Key::CommonStageNote => "common.stage-note",
            Key::CommonUnavailable => "common.unavailable",
            Key::DashboardCertificates => "dashboard.certificates",
            Key::DashboardCommittee => "dashboard.committee",
            Key::DashboardRounds => "dashboard.rounds",
            Key::DashboardStatus => "dashboard.status",
            Key::DashboardTitle => "dashboard.title",
            Key::ExplorerBatches => "explorer.batches",
            Key::ExplorerCertificates => "explorer.certificates",
            Key::ExplorerChannels => "explorer.channels",
            Key::ExplorerRoundDetail => "explorer.round-detail",
            Key::ExplorerRounds => "explorer.rounds",
            Key::ExplorerShards => "explorer.shards",
            Key::ExplorerTitle => "explorer.title",
            Key::ExplorerTransaction => "explorer.transaction",
            Key::ExplorerTransactionDetail => "explorer.transaction-detail",
            Key::NavAgent => "nav.agent",
            Key::NavDashboard => "nav.dashboard",
            Key::NavExplorer => "nav.explorer",
            Key::NavHome => "nav.home",
            Key::NavSettings => "nav.settings",
            Key::NavWallet => "nav.wallet",
            Key::SettingsLanguage => "settings.language",
            Key::SettingsTheme => "settings.theme",
            Key::SettingsThemeDark => "settings.theme-dark",
            Key::SettingsThemeLight => "settings.theme-light",
            Key::SettingsTitle => "settings.title",
            Key::WalletAddress => "wallet.address",
            Key::WalletBalance => "wallet.balance",
            Key::WalletHistory => "wallet.history",
            Key::WalletReceive => "wallet.receive",
            Key::WalletSend => "wallet.send",
            Key::WalletTitle => "wallet.title",
        }
    }
}

const EN: &[(&str, &str)] = &[
    ("agent.activity", "Tasks and settlements"),
    ("agent.title", "Agent Activity"),
    ("app.stage0", "Stage 0 — foundation in development"),
    ("app.title", "UltraFasterCoin"),
    ("common.cancel", "Cancel"),
    ("common.error", "Error"),
    ("common.loading", "Loading…"),
    ("common.ok", "OK"),
    ("common.retry", "Retry"),
    ("common.stage-note", "Appears in a later stage"),
    ("common.unavailable", "Unavailable"),
    ("dashboard.certificates", "Certificates"),
    ("dashboard.committee", "Committee"),
    ("dashboard.rounds", "DAG rounds"),
    ("dashboard.status", "Status"),
    ("dashboard.title", "Node Dashboard"),
    ("explorer.batches", "Batches"),
    ("explorer.certificates", "Certificates"),
    ("explorer.channels", "Channels"),
    ("explorer.round-detail", "Round detail"),
    ("explorer.rounds", "Rounds"),
    ("explorer.shards", "Shards"),
    ("explorer.title", "Explorer"),
    ("explorer.transaction", "Transaction"),
    ("explorer.transaction-detail", "Transaction detail"),
    ("nav.agent", "Agent Activity"),
    ("nav.dashboard", "Node Dashboard"),
    ("nav.explorer", "Explorer"),
    ("nav.home", "Home"),
    ("nav.settings", "Settings"),
    ("nav.wallet", "Wallet"),
    ("settings.language", "Language"),
    ("settings.theme", "Theme"),
    ("settings.theme-dark", "Dark"),
    ("settings.theme-light", "Light"),
    ("settings.title", "Settings"),
    ("wallet.address", "Address"),
    ("wallet.balance", "Balance"),
    ("wallet.history", "History"),
    ("wallet.receive", "Receive"),
    ("wallet.send", "Send"),
    ("wallet.title", "Wallet"),
];

const RU: &[(&str, &str)] = &[
    ("agent.activity", "Задачи и расчёты"),
    ("agent.title", "Активность агента"),
    ("app.stage0", "Stage 0 — фундамент в разработке"),
    ("app.title", "UltraFasterCoin"),
    ("common.cancel", "Отмена"),
    ("common.error", "Ошибка"),
    ("common.loading", "Загрузка…"),
    ("common.ok", "ОК"),
    ("common.retry", "Повторить"),
    ("common.stage-note", "Появится в следующей стадии"),
    ("common.unavailable", "Недоступно"),
    ("dashboard.certificates", "Сертификаты"),
    ("dashboard.committee", "Комитет"),
    ("dashboard.rounds", "DAG-раунды"),
    ("dashboard.status", "Статус"),
    ("dashboard.title", "Панель узла"),
    ("explorer.batches", "Батчи"),
    ("explorer.certificates", "Сертификаты"),
    ("explorer.channels", "Каналы"),
    ("explorer.round-detail", "Детали раунда"),
    ("explorer.rounds", "Раунды"),
    ("explorer.shards", "Шарды"),
    ("explorer.title", "Обозреватель"),
    ("explorer.transaction", "Транзакция"),
    ("explorer.transaction-detail", "Детали транзакции"),
    ("nav.agent", "Активность агента"),
    ("nav.dashboard", "Панель узла"),
    ("nav.explorer", "Обозреватель"),
    ("nav.home", "Главная"),
    ("nav.settings", "Настройки"),
    ("nav.wallet", "Кошелёк"),
    ("settings.language", "Язык"),
    ("settings.theme", "Тема"),
    ("settings.theme-dark", "Тёмная"),
    ("settings.theme-light", "Светлая"),
    ("settings.title", "Настройки"),
    ("wallet.address", "Адрес"),
    ("wallet.balance", "Баланс"),
    ("wallet.history", "История"),
    ("wallet.receive", "Получить"),
    ("wallet.send", "Отправить"),
    ("wallet.title", "Кошелёк"),
];

const ZH: &[(&str, &str)] = &[
    ("agent.activity", "任务与结算"),
    ("agent.title", "代理活动"),
    ("app.stage0", "阶段 0 — 基础开发中"),
    ("app.title", "UltraFasterCoin"),
    ("common.cancel", "取消"),
    ("common.error", "错误"),
    ("common.loading", "加载中…"),
    ("common.ok", "确定"),
    ("common.retry", "重试"),
    ("common.stage-note", "将在后续阶段推出"),
    ("common.unavailable", "不可用"),
    ("dashboard.certificates", "证书"),
    ("dashboard.committee", "委员会"),
    ("dashboard.rounds", "DAG 轮次"),
    ("dashboard.status", "状态"),
    ("dashboard.title", "节点面板"),
    ("explorer.batches", "批次"),
    ("explorer.certificates", "证书"),
    ("explorer.channels", "通道"),
    ("explorer.round-detail", "轮次详情"),
    ("explorer.rounds", "轮次"),
    ("explorer.shards", "分片"),
    ("explorer.title", "区块浏览器"),
    ("explorer.transaction", "交易"),
    ("explorer.transaction-detail", "交易详情"),
    ("nav.agent", "代理活动"),
    ("nav.dashboard", "节点面板"),
    ("nav.explorer", "区块浏览器"),
    ("nav.home", "首页"),
    ("nav.settings", "设置"),
    ("nav.wallet", "钱包"),
    ("settings.language", "语言"),
    ("settings.theme", "主题"),
    ("settings.theme-dark", "深色"),
    ("settings.theme-light", "浅色"),
    ("settings.title", "设置"),
    ("wallet.address", "地址"),
    ("wallet.balance", "余额"),
    ("wallet.history", "历史记录"),
    ("wallet.receive", "接收"),
    ("wallet.send", "发送"),
    ("wallet.title", "钱包"),
];

fn table(locale: Locale) -> &'static [(&'static str, &'static str)] {
    match locale {
        Locale::En => EN,
        Locale::Ru => RU,
        Locale::Zh => ZH,
    }
}

/// Возвращает перевод ключа для локали (по умолчанию `en`).
pub fn lookup(locale: Locale, key: Key) -> &'static str {
    let path = key.path();
    table(locale)
        .iter()
        .find(|(candidate, _)| *candidate == path)
        .map(|(_, value)| *value)
        .unwrap_or(path)
}
