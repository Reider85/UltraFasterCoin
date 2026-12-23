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
    /// `nav.tx-builder`.
    NavTxBuilder,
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
    /// `tx.account`.
    TxAccount,
    /// `tx.amount`.
    TxAmount,
    /// `tx.blob-note`.
    TxBlobNote,
    /// `tx.chain-id`.
    TxChainId,
    /// `tx.code`.
    TxCode,
    /// `tx.contract`.
    TxContract,
    /// `tx.error-address-network`.
    TxErrorAddressNetwork,
    /// `tx.error-blob-unavailable`.
    TxErrorBlobUnavailable,
    /// `tx.error-canonical`.
    TxErrorCanonical,
    /// `tx.error-chain-id`.
    TxErrorChainId,
    /// `tx.error-code-too-large`.
    TxErrorCodeTooLarge,
    /// `tx.error-import-mismatch`.
    TxErrorImportMismatch,
    /// `tx.error-invalid-account`.
    TxErrorInvalidAccount,
    /// `tx.error-invalid-address`.
    TxErrorInvalidAddress,
    /// `tx.error-invalid-amount`.
    TxErrorInvalidAmount,
    /// `tx.error-invalid-contract`.
    TxErrorInvalidContract,
    /// `tx.error-invalid-gas`.
    TxErrorInvalidGas,
    /// `tx.error-invalid-hex`.
    TxErrorInvalidHex,
    /// `tx.error-invalid-nonce`.
    TxErrorInvalidNonce,
    /// `tx.error-io`.
    TxErrorIo,
    /// `tx.error-locked`.
    TxErrorLocked,
    /// `tx.error-nonce-replay`.
    TxErrorNonceReplay,
    /// `tx.error-nothing-signed`.
    TxErrorNothingSigned,
    /// `tx.error-shape`.
    TxErrorShape,
    /// `tx.error-stake-below-min`.
    TxErrorStakeBelowMin,
    /// `tx.error-zero-amount`.
    TxErrorZeroAmount,
    /// `tx.export`.
    TxExport,
    /// `tx.export-file`.
    TxExportFile,
    /// `tx.gas-limit`.
    TxGasLimit,
    /// `tx.import`.
    TxImport,
    /// `tx.input`.
    TxInput,
    /// `tx.nonce`.
    TxNonce,
    /// `tx.nonce-next`.
    TxNonceNext,
    /// `tx.nonce-stage-note`.
    TxNonceStageNote,
    /// `tx.recipient`.
    TxRecipient,
    /// `tx.replay-warning`.
    TxReplayWarning,
    /// `tx.sign`.
    TxSign,
    /// `tx.signed`.
    TxSigned,
    /// `tx.title`.
    TxTitle,
    /// `tx.txid`.
    TxTxid,
    /// `tx.type`.
    TxType,
    /// `tx.type-blob`.
    TxTypeBlob,
    /// `tx.type-call`.
    TxTypeCall,
    /// `tx.type-create`.
    TxTypeCreate,
    /// `tx.type-stake-deposit`.
    TxTypeStakeDeposit,
    /// `tx.type-stake-withdraw`.
    TxTypeStakeWithdraw,
    /// `tx.type-transfer`.
    TxTypeTransfer,
    /// `tx.unlock`.
    TxUnlock,
    /// `tx.validator`.
    TxValidator,
    /// `tx.verified`.
    TxVerified,
    /// `tx.verify`.
    TxVerify,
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
        Key::NavTxBuilder,
        Key::NavWallet,
        Key::SettingsLanguage,
        Key::SettingsTheme,
        Key::SettingsThemeDark,
        Key::SettingsThemeLight,
        Key::SettingsTitle,
        Key::TxAccount,
        Key::TxAmount,
        Key::TxBlobNote,
        Key::TxChainId,
        Key::TxCode,
        Key::TxContract,
        Key::TxErrorAddressNetwork,
        Key::TxErrorBlobUnavailable,
        Key::TxErrorCanonical,
        Key::TxErrorChainId,
        Key::TxErrorCodeTooLarge,
        Key::TxErrorImportMismatch,
        Key::TxErrorInvalidAccount,
        Key::TxErrorInvalidAddress,
        Key::TxErrorInvalidAmount,
        Key::TxErrorInvalidContract,
        Key::TxErrorInvalidGas,
        Key::TxErrorInvalidHex,
        Key::TxErrorInvalidNonce,
        Key::TxErrorIo,
        Key::TxErrorLocked,
        Key::TxErrorNonceReplay,
        Key::TxErrorNothingSigned,
        Key::TxErrorShape,
        Key::TxErrorStakeBelowMin,
        Key::TxErrorZeroAmount,
        Key::TxExport,
        Key::TxExportFile,
        Key::TxGasLimit,
        Key::TxImport,
        Key::TxInput,
        Key::TxNonce,
        Key::TxNonceNext,
        Key::TxNonceStageNote,
        Key::TxRecipient,
        Key::TxReplayWarning,
        Key::TxSign,
        Key::TxSigned,
        Key::TxTitle,
        Key::TxTxid,
        Key::TxType,
        Key::TxTypeBlob,
        Key::TxTypeCall,
        Key::TxTypeCreate,
        Key::TxTypeStakeDeposit,
        Key::TxTypeStakeWithdraw,
        Key::TxTypeTransfer,
        Key::TxUnlock,
        Key::TxValidator,
        Key::TxVerified,
        Key::TxVerify,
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
            Key::NavTxBuilder => "nav.tx-builder",
            Key::NavWallet => "nav.wallet",
            Key::SettingsLanguage => "settings.language",
            Key::SettingsTheme => "settings.theme",
            Key::SettingsThemeDark => "settings.theme-dark",
            Key::SettingsThemeLight => "settings.theme-light",
            Key::SettingsTitle => "settings.title",
            Key::TxAccount => "tx.account",
            Key::TxAmount => "tx.amount",
            Key::TxBlobNote => "tx.blob-note",
            Key::TxChainId => "tx.chain-id",
            Key::TxCode => "tx.code",
            Key::TxContract => "tx.contract",
            Key::TxErrorAddressNetwork => "tx.error-address-network",
            Key::TxErrorBlobUnavailable => "tx.error-blob-unavailable",
            Key::TxErrorCanonical => "tx.error-canonical",
            Key::TxErrorChainId => "tx.error-chain-id",
            Key::TxErrorCodeTooLarge => "tx.error-code-too-large",
            Key::TxErrorImportMismatch => "tx.error-import-mismatch",
            Key::TxErrorInvalidAccount => "tx.error-invalid-account",
            Key::TxErrorInvalidAddress => "tx.error-invalid-address",
            Key::TxErrorInvalidAmount => "tx.error-invalid-amount",
            Key::TxErrorInvalidContract => "tx.error-invalid-contract",
            Key::TxErrorInvalidGas => "tx.error-invalid-gas",
            Key::TxErrorInvalidHex => "tx.error-invalid-hex",
            Key::TxErrorInvalidNonce => "tx.error-invalid-nonce",
            Key::TxErrorIo => "tx.error-io",
            Key::TxErrorLocked => "tx.error-locked",
            Key::TxErrorNonceReplay => "tx.error-nonce-replay",
            Key::TxErrorNothingSigned => "tx.error-nothing-signed",
            Key::TxErrorShape => "tx.error-shape",
            Key::TxErrorStakeBelowMin => "tx.error-stake-below-min",
            Key::TxErrorZeroAmount => "tx.error-zero-amount",
            Key::TxExport => "tx.export",
            Key::TxExportFile => "tx.export-file",
            Key::TxGasLimit => "tx.gas-limit",
            Key::TxImport => "tx.import",
            Key::TxInput => "tx.input",
            Key::TxNonce => "tx.nonce",
            Key::TxNonceNext => "tx.nonce-next",
            Key::TxNonceStageNote => "tx.nonce-stage-note",
            Key::TxRecipient => "tx.recipient",
            Key::TxReplayWarning => "tx.replay-warning",
            Key::TxSign => "tx.sign",
            Key::TxSigned => "tx.signed",
            Key::TxTitle => "tx.title",
            Key::TxTxid => "tx.txid",
            Key::TxType => "tx.type",
            Key::TxTypeBlob => "tx.type-blob",
            Key::TxTypeCall => "tx.type-call",
            Key::TxTypeCreate => "tx.type-create",
            Key::TxTypeStakeDeposit => "tx.type-stake-deposit",
            Key::TxTypeStakeWithdraw => "tx.type-stake-withdraw",
            Key::TxTypeTransfer => "tx.type-transfer",
            Key::TxUnlock => "tx.unlock",
            Key::TxValidator => "tx.validator",
            Key::TxVerified => "tx.verified",
            Key::TxVerify => "tx.verify",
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
    ("nav.tx-builder", "New transaction"),
    ("nav.wallet", "Wallet"),
    ("settings.language", "Language"),
    ("settings.theme", "Theme"),
    ("settings.theme-dark", "Dark"),
    ("settings.theme-light", "Light"),
    ("settings.title", "Settings"),
    ("tx.account", "Account index"),
    ("tx.amount", "Amount (base units)"),
    (
        "tx.blob-note",
        "Blob transactions are DA-ready only in Stage 8",
    ),
    ("tx.chain-id", "Chain ID (from network)"),
    ("tx.code", "WASM code (hex)"),
    ("tx.contract", "Contract key (SMT, hex)"),
    (
        "tx.error-address-network",
        "Address belongs to a different network (HRP mismatch)",
    ),
    (
        "tx.error-blob-unavailable",
        "Blob DA is available in Stage 8",
    ),
    ("tx.error-canonical", "Invalid canonical transaction bytes"),
    (
        "tx.error-chain-id",
        "Transaction chain_id does not match selected network",
    ),
    ("tx.error-code-too-large", "Contract code exceeds 24 KB"),
    (
        "tx.error-import-mismatch",
        "Imported transaction does not match the last signed transaction",
    ),
    (
        "tx.error-invalid-account",
        "Account index must be a non-negative integer",
    ),
    ("tx.error-invalid-address", "Invalid bech32 address"),
    (
        "tx.error-invalid-amount",
        "Amount must be a positive integer",
    ),
    (
        "tx.error-invalid-contract",
        "Contract key must be 32-byte hex",
    ),
    (
        "tx.error-invalid-gas",
        "Gas limit must be a positive integer",
    ),
    ("tx.error-invalid-hex", "Invalid hex input"),
    (
        "tx.error-invalid-nonce",
        "Nonce must be a non-negative integer",
    ),
    ("tx.error-io", "Transaction file error"),
    ("tx.error-locked", "Unlock the keystore before signing"),
    (
        "tx.error-nonce-replay",
        "Nonce already used or behind local counter (replay)",
    ),
    (
        "tx.error-nothing-signed",
        "Sign a transaction before exporting",
    ),
    ("tx.error-shape", "Transaction shape validation failed"),
    (
        "tx.error-stake-below-min",
        "Stake deposit is below the minimum",
    ),
    ("tx.error-zero-amount", "Amount must be greater than zero"),
    ("tx.export", "Export hex"),
    ("tx.export-file", "Export to file"),
    ("tx.gas-limit", "Gas limit"),
    ("tx.import", "Import hex"),
    ("tx.input", "Call input (hex)"),
    ("tx.nonce", "Nonce"),
    ("tx.nonce-next", "Next nonce hint"),
    (
        "tx.nonce-stage-note",
        "Automatic nonce tracking requires chain state (Stage 2+)",
    ),
    ("tx.recipient", "Recipient (bech32)"),
    (
        "tx.replay-warning",
        "Replay warning: nonce already used or behind local counter",
    ),
    ("tx.sign", "Sign"),
    ("tx.signed", "Signed and verified; canonical bytes ready"),
    ("tx.title", "New transaction (offline)"),
    ("tx.txid", "txid (blake3)"),
    ("tx.type", "Transaction type"),
    ("tx.type-blob", "Blob (DA — Stage 8)"),
    ("tx.type-call", "Call contract"),
    ("tx.type-create", "Create contract"),
    ("tx.type-stake-deposit", "Stake deposit"),
    ("tx.type-stake-withdraw", "Stake withdraw"),
    ("tx.type-transfer", "Transfer"),
    ("tx.unlock", "Unlock keystore"),
    ("tx.validator", "Validator (bech32)"),
    ("tx.verified", "Signature verified"),
    ("tx.verify", "Verify"),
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
    ("nav.tx-builder", "Новая транзакция"),
    ("nav.wallet", "Кошелёк"),
    ("settings.language", "Язык"),
    ("settings.theme", "Тема"),
    ("settings.theme-dark", "Тёмная"),
    ("settings.theme-light", "Светлая"),
    ("settings.title", "Настройки"),
    ("tx.account", "Индекс аккаунта"),
    ("tx.amount", "Сумма (базисные единицы)"),
    (
        "tx.blob-note",
        "Blob-транзакции получат DA только в Stage 8",
    ),
    ("tx.chain-id", "Chain ID (из сети)"),
    ("tx.code", "Байткод WASM (hex)"),
    ("tx.contract", "Ключ контракта (SMT, hex)"),
    (
        "tx.error-address-network",
        "Адрес другой сети (HRP не совпадает)",
    ),
    ("tx.error-blob-unavailable", "Blob DA появится в Stage 8"),
    (
        "tx.error-canonical",
        "Некорректные канонические байты транзакции",
    ),
    (
        "tx.error-chain-id",
        "chain_id транзакции не совпадает с выбранной сетью",
    ),
    (
        "tx.error-code-too-large",
        "Байткод контракта превышает 24 КБ",
    ),
    (
        "tx.error-import-mismatch",
        "Импортированная транзакция не совпадает с последней подписанной",
    ),
    (
        "tx.error-invalid-account",
        "Индекс аккаунта должен быть неотрицательным целым числом",
    ),
    ("tx.error-invalid-address", "Некорректный bech32-адрес"),
    (
        "tx.error-invalid-amount",
        "Сумма должна быть положительным целым числом",
    ),
    (
        "tx.error-invalid-contract",
        "Ключ контракта должен быть 32-байтовым hex",
    ),
    (
        "tx.error-invalid-gas",
        "Лимит gas должен быть положительным целым числом",
    ),
    ("tx.error-invalid-hex", "Некорректный hex-ввод"),
    (
        "tx.error-invalid-nonce",
        "Nonce должен быть неотрицательным целым числом",
    ),
    ("tx.error-io", "Ошибка файла транзакции"),
    ("tx.error-locked", "Разблокируйте keystore перед подписью"),
    (
        "tx.error-nonce-replay",
        "Nonce уже использован или меньше локального счётчика (replay)",
    ),
    (
        "tx.error-nothing-signed",
        "Подпишите транзакцию перед экспортом",
    ),
    ("tx.error-shape", "Проверка формы транзакции не прошла"),
    ("tx.error-stake-below-min", "Депозит стейка ниже минимума"),
    ("tx.error-zero-amount", "Сумма должна быть больше нуля"),
    ("tx.export", "Экспорт hex"),
    ("tx.export-file", "Экспорт в файл"),
    ("tx.gas-limit", "Лимит gas"),
    ("tx.import", "Импорт hex"),
    ("tx.input", "Вход вызова (hex)"),
    ("tx.nonce", "Nonce"),
    ("tx.nonce-next", "Подсказка: следующий nonce"),
    (
        "tx.nonce-stage-note",
        "Автоматический учёт nonce требует состояния цепи (Stage 2+)",
    ),
    ("tx.recipient", "Получатель (bech32)"),
    (
        "tx.replay-warning",
        "Предупреждение replay: nonce уже использован или меньше локального счётчика",
    ),
    ("tx.sign", "Подписать"),
    (
        "tx.signed",
        "Подписано и проверено; канонические байты готовы",
    ),
    ("tx.title", "Новая транзакция (офлайн)"),
    ("tx.txid", "txid (blake3)"),
    ("tx.type", "Тип транзакции"),
    ("tx.type-blob", "Blob (DA — Stage 8)"),
    ("tx.type-call", "Вызов контракта"),
    ("tx.type-create", "Создать контракт"),
    ("tx.type-stake-deposit", "Депозит стейка"),
    ("tx.type-stake-withdraw", "Вывод стейка"),
    ("tx.type-transfer", "Перевод"),
    ("tx.unlock", "Разблокировать keystore"),
    ("tx.validator", "Валидатор (bech32)"),
    ("tx.verified", "Подпись подтверждена"),
    ("tx.verify", "Проверить"),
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
    ("nav.tx-builder", "新建交易"),
    ("nav.wallet", "钱包"),
    ("settings.language", "语言"),
    ("settings.theme", "主题"),
    ("settings.theme-dark", "深色"),
    ("settings.theme-light", "浅色"),
    ("settings.title", "设置"),
    ("tx.account", "账户索引"),
    ("tx.amount", "金额（基本单位）"),
    ("tx.blob-note", "Blob 交易的 DA 仅在阶段 8 提供"),
    ("tx.chain-id", "Chain ID（来自网络）"),
    ("tx.code", "WASM 字节码 (hex)"),
    ("tx.contract", "合约密钥 (SMT, hex)"),
    ("tx.error-address-network", "地址属于其他网络（HRP 不匹配）"),
    ("tx.error-blob-unavailable", "Blob DA 将在阶段 8 提供"),
    ("tx.error-canonical", "规范交易字节无效"),
    ("tx.error-chain-id", "交易的 chain_id 与所选网络不匹配"),
    ("tx.error-code-too-large", "合约字节码超过 24 KB"),
    (
        "tx.error-import-mismatch",
        "导入的交易与最近签名的交易不一致",
    ),
    ("tx.error-invalid-account", "账户索引必须为非负整数"),
    ("tx.error-invalid-address", "bech32 地址无效"),
    ("tx.error-invalid-amount", "金额必须为正整数"),
    ("tx.error-invalid-contract", "合约密钥必须为 32 字节 hex"),
    ("tx.error-invalid-gas", "Gas 上限必须为正整数"),
    ("tx.error-invalid-hex", "hex 输入无效"),
    ("tx.error-invalid-nonce", "nonce 必须为非负整数"),
    ("tx.error-io", "交易文件错误"),
    ("tx.error-locked", "签名前请先解锁 keystore"),
    (
        "tx.error-nonce-replay",
        "nonce 已使用或小于本地计数器（重放）",
    ),
    ("tx.error-nothing-signed", "导出前请先签名交易"),
    ("tx.error-shape", "交易结构校验失败"),
    ("tx.error-stake-below-min", "质押存入低于最小值"),
    ("tx.error-zero-amount", "金额必须大于零"),
    ("tx.export", "导出 hex"),
    ("tx.export-file", "导出到文件"),
    ("tx.gas-limit", "Gas 上限"),
    ("tx.import", "导入 hex"),
    ("tx.input", "调用输入 (hex)"),
    ("tx.nonce", "Nonce"),
    ("tx.nonce-next", "下一个 nonce 提示"),
    (
        "tx.nonce-stage-note",
        "自动 nonce 跟踪需要链上状态（阶段 2+）",
    ),
    ("tx.recipient", "接收方 (bech32)"),
    (
        "tx.replay-warning",
        "重放警告：nonce 已使用或小于本地计数器",
    ),
    ("tx.sign", "签名"),
    ("tx.signed", "已签名并验证；规范字节已就绪"),
    ("tx.title", "新建交易（离线）"),
    ("tx.txid", "txid (blake3)"),
    ("tx.type", "交易类型"),
    ("tx.type-blob", "Blob（DA — 阶段 8）"),
    ("tx.type-call", "调用合约"),
    ("tx.type-create", "部署合约"),
    ("tx.type-stake-deposit", "质押存入"),
    ("tx.type-stake-withdraw", "质押取出"),
    ("tx.type-transfer", "转账"),
    ("tx.unlock", "解锁 keystore"),
    ("tx.validator", "验证者 (bech32)"),
    ("tx.verified", "签名验证通过"),
    ("tx.verify", "验证"),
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
