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
    /// `wallet.accounts`.
    WalletAccounts,
    /// `wallet.address`.
    WalletAddress,
    /// `wallet.balance`.
    WalletBalance,
    /// `wallet.confirm-password`.
    WalletConfirmPassword,
    /// `wallet.create`.
    WalletCreate,
    /// `wallet.error-confirm-required`.
    WalletErrorConfirmRequired,
    /// `wallet.error-empty-password`.
    WalletErrorEmptyPassword,
    /// `wallet.error-invalid-mnemonic`.
    WalletErrorInvalidMnemonic,
    /// `wallet.error-invalid-password`.
    WalletErrorInvalidPassword,
    /// `wallet.error-io`.
    WalletErrorIo,
    /// `wallet.error-password-mismatch`.
    WalletErrorPasswordMismatch,
    /// `wallet.error-unsupported`.
    WalletErrorUnsupported,
    /// `wallet.hd-path`.
    WalletHdPath,
    /// `wallet.history`.
    WalletHistory,
    /// `wallet.keystore-opened`.
    WalletKeystoreOpened,
    /// `wallet.keystore-path`.
    WalletKeystorePath,
    /// `wallet.keystore-saved`.
    WalletKeystoreSaved,
    /// `wallet.network`.
    WalletNetwork,
    /// `wallet.network-mainnet`.
    WalletNetworkMainnet,
    /// `wallet.network-regtest`.
    WalletNetworkRegtest,
    /// `wallet.network-testnet`.
    WalletNetworkTestnet,
    /// `wallet.open`.
    WalletOpen,
    /// `wallet.password`.
    WalletPassword,
    /// `wallet.receive`.
    WalletReceive,
    /// `wallet.recovery-confirm`.
    WalletRecoveryConfirm,
    /// `wallet.recovery-phrase`.
    WalletRecoveryPhrase,
    /// `wallet.recovery-warning`.
    WalletRecoveryWarning,
    /// `wallet.save-keystore`.
    WalletSaveKeystore,
    /// `wallet.send`.
    WalletSend,
    /// `wallet.stage-note`.
    WalletStageNote,
    /// `wallet.title`.
    WalletTitle,
    /// `wallet.unlock`.
    WalletUnlock,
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
        Key::WalletAccounts,
        Key::WalletAddress,
        Key::WalletBalance,
        Key::WalletConfirmPassword,
        Key::WalletCreate,
        Key::WalletErrorConfirmRequired,
        Key::WalletErrorEmptyPassword,
        Key::WalletErrorInvalidMnemonic,
        Key::WalletErrorInvalidPassword,
        Key::WalletErrorIo,
        Key::WalletErrorPasswordMismatch,
        Key::WalletErrorUnsupported,
        Key::WalletHdPath,
        Key::WalletHistory,
        Key::WalletKeystoreOpened,
        Key::WalletKeystorePath,
        Key::WalletKeystoreSaved,
        Key::WalletNetwork,
        Key::WalletNetworkMainnet,
        Key::WalletNetworkRegtest,
        Key::WalletNetworkTestnet,
        Key::WalletOpen,
        Key::WalletPassword,
        Key::WalletReceive,
        Key::WalletRecoveryConfirm,
        Key::WalletRecoveryPhrase,
        Key::WalletRecoveryWarning,
        Key::WalletSaveKeystore,
        Key::WalletSend,
        Key::WalletStageNote,
        Key::WalletTitle,
        Key::WalletUnlock,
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
            Key::WalletAccounts => "wallet.accounts",
            Key::WalletAddress => "wallet.address",
            Key::WalletBalance => "wallet.balance",
            Key::WalletConfirmPassword => "wallet.confirm-password",
            Key::WalletCreate => "wallet.create",
            Key::WalletErrorConfirmRequired => "wallet.error-confirm-required",
            Key::WalletErrorEmptyPassword => "wallet.error-empty-password",
            Key::WalletErrorInvalidMnemonic => "wallet.error-invalid-mnemonic",
            Key::WalletErrorInvalidPassword => "wallet.error-invalid-password",
            Key::WalletErrorIo => "wallet.error-io",
            Key::WalletErrorPasswordMismatch => "wallet.error-password-mismatch",
            Key::WalletErrorUnsupported => "wallet.error-unsupported",
            Key::WalletHdPath => "wallet.hd-path",
            Key::WalletHistory => "wallet.history",
            Key::WalletKeystoreOpened => "wallet.keystore-opened",
            Key::WalletKeystorePath => "wallet.keystore-path",
            Key::WalletKeystoreSaved => "wallet.keystore-saved",
            Key::WalletNetwork => "wallet.network",
            Key::WalletNetworkMainnet => "wallet.network-mainnet",
            Key::WalletNetworkRegtest => "wallet.network-regtest",
            Key::WalletNetworkTestnet => "wallet.network-testnet",
            Key::WalletOpen => "wallet.open",
            Key::WalletPassword => "wallet.password",
            Key::WalletReceive => "wallet.receive",
            Key::WalletRecoveryConfirm => "wallet.recovery-confirm",
            Key::WalletRecoveryPhrase => "wallet.recovery-phrase",
            Key::WalletRecoveryWarning => "wallet.recovery-warning",
            Key::WalletSaveKeystore => "wallet.save-keystore",
            Key::WalletSend => "wallet.send",
            Key::WalletStageNote => "wallet.stage-note",
            Key::WalletTitle => "wallet.title",
            Key::WalletUnlock => "wallet.unlock",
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
    ("wallet.accounts", "Derived accounts"),
    ("wallet.address", "Address"),
    ("wallet.balance", "Balance"),
    ("wallet.confirm-password", "Confirm password"),
    ("wallet.create", "Create keystore"),
    (
        "wallet.error-confirm-required",
        "Confirm you have saved the recovery phrase",
    ),
    ("wallet.error-empty-password", "Password must not be empty"),
    ("wallet.error-invalid-mnemonic", "Invalid recovery phrase"),
    (
        "wallet.error-invalid-password",
        "Invalid password or corrupted keystore",
    ),
    ("wallet.error-io", "Keystore file error"),
    ("wallet.error-password-mismatch", "Passwords do not match"),
    ("wallet.error-unsupported", "Wallet operation failed"),
    ("wallet.hd-path", "HD path"),
    ("wallet.history", "History"),
    ("wallet.keystore-opened", "Keystore unlocked"),
    ("wallet.keystore-path", "Keystore file"),
    (
        "wallet.keystore-saved",
        "Keystore saved, recovery phrase cleared from memory",
    ),
    ("wallet.network", "Network"),
    ("wallet.network-mainnet", "Mainnet (ufc1)"),
    ("wallet.network-regtest", "Regtest (rufc1)"),
    ("wallet.network-testnet", "Testnet (tufc1)"),
    ("wallet.open", "Open keystore"),
    ("wallet.password", "Password"),
    ("wallet.receive", "Receive"),
    ("wallet.recovery-confirm", "I have saved my recovery phrase"),
    ("wallet.recovery-phrase", "Recovery phrase (shown once)"),
    (
        "wallet.recovery-warning",
        "Write down these words offline. After closing this screen they cannot be shown again.",
    ),
    ("wallet.save-keystore", "Save keystore"),
    ("wallet.send", "Send"),
    (
        "wallet.stage-note",
        "Balances and transaction history require network/API (Stage 2+)",
    ),
    ("wallet.title", "Wallet"),
    ("wallet.unlock", "Unlock"),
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
    ("wallet.accounts", "Деривированные аккаунты"),
    ("wallet.address", "Адрес"),
    ("wallet.balance", "Баланс"),
    ("wallet.confirm-password", "Подтверждение пароля"),
    ("wallet.create", "Создать keystore"),
    (
        "wallet.error-confirm-required",
        "Подтвердите сохранение фразы восстановления",
    ),
    ("wallet.error-empty-password", "Пароль не может быть пустым"),
    (
        "wallet.error-invalid-mnemonic",
        "Неверная фраза восстановления",
    ),
    (
        "wallet.error-invalid-password",
        "Неверный пароль или повреждённый keystore",
    ),
    ("wallet.error-io", "Ошибка файла keystore"),
    ("wallet.error-password-mismatch", "Пароли не совпадают"),
    (
        "wallet.error-unsupported",
        "Операция кошелька завершилась ошибкой",
    ),
    ("wallet.hd-path", "HD-путь"),
    ("wallet.history", "История"),
    ("wallet.keystore-opened", "Keystore разблокирован"),
    ("wallet.keystore-path", "Файл keystore"),
    (
        "wallet.keystore-saved",
        "Keystore сохранён, фраза восстановления заёрта из памяти",
    ),
    ("wallet.network", "Сеть"),
    ("wallet.network-mainnet", "Mainnet (ufc1)"),
    ("wallet.network-regtest", "Regtest (rufc1)"),
    ("wallet.network-testnet", "Testnet (tufc1)"),
    ("wallet.open", "Открыть keystore"),
    ("wallet.password", "Пароль"),
    ("wallet.receive", "Получить"),
    ("wallet.recovery-confirm", "Я сохранил фразу восстановления"),
    (
        "wallet.recovery-phrase",
        "Фраза восстановления (показывается один раз)",
    ),
    (
        "wallet.recovery-warning",
        "Запишите эти слова офлайн. После закрытия экрана их нельзя будет показать снова.",
    ),
    ("wallet.save-keystore", "Сохранить keystore"),
    ("wallet.send", "Отправить"),
    (
        "wallet.stage-note",
        "Балансы и история транзакций требуют сети/API (Stage 2+)",
    ),
    ("wallet.title", "Кошелёк"),
    ("wallet.unlock", "Разблокировать"),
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
    ("wallet.accounts", "派生账户"),
    ("wallet.address", "地址"),
    ("wallet.balance", "余额"),
    ("wallet.confirm-password", "确认密码"),
    ("wallet.create", "创建 keystore"),
    ("wallet.error-confirm-required", "请确认已保存助记词"),
    ("wallet.error-empty-password", "密码不能为空"),
    ("wallet.error-invalid-mnemonic", "助记词无效"),
    ("wallet.error-invalid-password", "密码错误或 keystore 损坏"),
    ("wallet.error-io", "Keystore 文件错误"),
    ("wallet.error-password-mismatch", "两次输入的密码不一致"),
    ("wallet.error-unsupported", "钱包操作失败"),
    ("wallet.hd-path", "HD 路径"),
    ("wallet.history", "历史记录"),
    ("wallet.keystore-opened", "Keystore 已解锁"),
    ("wallet.keystore-path", "Keystore 文件"),
    (
        "wallet.keystore-saved",
        "Keystore 已保存，助记词已从内存清除",
    ),
    ("wallet.network", "网络"),
    ("wallet.network-mainnet", "主网 (ufc1)"),
    ("wallet.network-regtest", "Regtest (rufc1)"),
    ("wallet.network-testnet", "测试网 (tufc1)"),
    ("wallet.open", "打开 keystore"),
    ("wallet.password", "密码"),
    ("wallet.receive", "接收"),
    ("wallet.recovery-confirm", "我已保存助记词"),
    ("wallet.recovery-phrase", "助记词（仅显示一次）"),
    (
        "wallet.recovery-warning",
        "请离线抄写这些单词。关闭此界面后将无法再次显示。",
    ),
    ("wallet.save-keystore", "保存 keystore"),
    ("wallet.send", "发送"),
    ("wallet.stage-note", "余额与交易历史需要网络/API（阶段 2+）"),
    ("wallet.title", "钱包"),
    ("wallet.unlock", "解锁"),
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
