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
    /// `common.empty`.
    CommonEmpty,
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
    /// `dashboard.address`.
    DashboardAddress,
    /// `dashboard.balance`.
    DashboardBalance,
    /// `dashboard.blocks`.
    DashboardBlocks,
    /// `dashboard.certificates`.
    DashboardCertificates,
    /// `dashboard.chain-id`.
    DashboardChainId,
    /// `dashboard.committee`.
    DashboardCommittee,
    /// `dashboard.dev-allocation`.
    DashboardDevAllocation,
    /// `dashboard.dev-allocation-note`.
    DashboardDevAllocationNote,
    /// `dashboard.error-address-network`.
    DashboardErrorAddressNetwork,
    /// `dashboard.error-chain-mismatch`.
    DashboardErrorChainMismatch,
    /// `dashboard.error-invalid-address`.
    DashboardErrorInvalidAddress,
    /// `dashboard.error-invalid-txid`.
    DashboardErrorInvalidTxid,
    /// `dashboard.error-node`.
    DashboardErrorNode,
    /// `dashboard.error-not-running`.
    DashboardErrorNotRunning,
    /// `dashboard.error-nothing-signed`.
    DashboardErrorNothingSigned,
    /// `dashboard.genesis-hash`.
    DashboardGenesisHash,
    /// `dashboard.history`.
    DashboardHistory,
    /// `dashboard.receipt`.
    DashboardReceipt,
    /// `dashboard.receipt-gas`.
    DashboardReceiptGas,
    /// `dashboard.receipt-logs`.
    DashboardReceiptLogs,
    /// `dashboard.receipt-not-found`.
    DashboardReceiptNotFound,
    /// `dashboard.receipt-status`.
    DashboardReceiptStatus,
    /// `dashboard.rounds`.
    DashboardRounds,
    /// `dashboard.stage-note`.
    DashboardStageNote,
    /// `dashboard.start`.
    DashboardStart,
    /// `dashboard.state-loss-warning`.
    DashboardStateLossWarning,
    /// `dashboard.state-root`.
    DashboardStateRoot,
    /// `dashboard.status`.
    DashboardStatus,
    /// `dashboard.status-running`.
    DashboardStatusRunning,
    /// `dashboard.status-stopped`.
    DashboardStatusStopped,
    /// `dashboard.stop`.
    DashboardStop,
    /// `dashboard.submit`.
    DashboardSubmit,
    /// `dashboard.submitted`.
    DashboardSubmitted,
    /// `dashboard.title`.
    DashboardTitle,
    /// `dashboard.txid-lookup`.
    DashboardTxidLookup,
    /// `dashboard.txs`.
    DashboardTxs,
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
    /// `inspect.chain-id`.
    InspectChainId,
    /// `inspect.clear`.
    InspectClear,
    /// `inspect.error-empty`.
    InspectErrorEmpty,
    /// `inspect.error-eof`.
    InspectErrorEof,
    /// `inspect.error-file`.
    InspectErrorFile,
    /// `inspect.error-invalid-chain`.
    InspectErrorInvalidChain,
    /// `inspect.error-invalid-hex`.
    InspectErrorInvalidHex,
    /// `inspect.error-invalid-tag`.
    InspectErrorInvalidTag,
    /// `inspect.error-invalid-version`.
    InspectErrorInvalidVersion,
    /// `inspect.error-limit`.
    InspectErrorLimit,
    /// `inspect.error-payload-mismatch`.
    InspectErrorPayloadMismatch,
    /// `inspect.error-shape`.
    InspectErrorShape,
    /// `inspect.error-trailing`.
    InspectErrorTrailing,
    /// `inspect.field-amount`.
    InspectFieldAmount,
    /// `inspect.field-code`.
    InspectFieldCode,
    /// `inspect.field-code-len`.
    InspectFieldCodeLen,
    /// `inspect.field-contract`.
    InspectFieldContract,
    /// `inspect.field-data`.
    InspectFieldData,
    /// `inspect.field-gas-limit`.
    InspectFieldGasLimit,
    /// `inspect.field-input`.
    InspectFieldInput,
    /// `inspect.field-to`.
    InspectFieldTo,
    /// `inspect.field-validator`.
    InspectFieldValidator,
    /// `inspect.format-version`.
    InspectFormatVersion,
    /// `inspect.input-label`.
    InspectInputLabel,
    /// `inspect.load-file`.
    InspectLoadFile,
    /// `inspect.nav`.
    InspectNav,
    /// `inspect.nonce`.
    InspectNonce,
    /// `inspect.payload`.
    InspectPayload,
    /// `inspect.result`.
    InspectResult,
    /// `inspect.sender-pubkey`.
    InspectSenderPubkey,
    /// `inspect.signature`.
    InspectSignature,
    /// `inspect.signature-stage-note`.
    InspectSignatureStageNote,
    /// `inspect.signature-status`.
    InspectSignatureStatus,
    /// `inspect.submit`.
    InspectSubmit,
    /// `inspect.title`.
    InspectTitle,
    /// `inspect.tx-type`.
    InspectTxType,
    /// `inspect.txid`.
    InspectTxid,
    /// `inspect.type-blob`.
    InspectTypeBlob,
    /// `inspect.type-call`.
    InspectTypeCall,
    /// `inspect.type-create`.
    InspectTypeCreate,
    /// `inspect.type-stake-deposit`.
    InspectTypeStakeDeposit,
    /// `inspect.type-stake-withdraw`.
    InspectTypeStakeWithdraw,
    /// `inspect.type-transfer`.
    InspectTypeTransfer,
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
        Key::CommonEmpty,
        Key::CommonError,
        Key::CommonLoading,
        Key::CommonOk,
        Key::CommonRetry,
        Key::CommonStageNote,
        Key::CommonUnavailable,
        Key::DashboardAddress,
        Key::DashboardBalance,
        Key::DashboardBlocks,
        Key::DashboardCertificates,
        Key::DashboardChainId,
        Key::DashboardCommittee,
        Key::DashboardDevAllocation,
        Key::DashboardDevAllocationNote,
        Key::DashboardErrorAddressNetwork,
        Key::DashboardErrorChainMismatch,
        Key::DashboardErrorInvalidAddress,
        Key::DashboardErrorInvalidTxid,
        Key::DashboardErrorNode,
        Key::DashboardErrorNotRunning,
        Key::DashboardErrorNothingSigned,
        Key::DashboardGenesisHash,
        Key::DashboardHistory,
        Key::DashboardReceipt,
        Key::DashboardReceiptGas,
        Key::DashboardReceiptLogs,
        Key::DashboardReceiptNotFound,
        Key::DashboardReceiptStatus,
        Key::DashboardRounds,
        Key::DashboardStageNote,
        Key::DashboardStart,
        Key::DashboardStateLossWarning,
        Key::DashboardStateRoot,
        Key::DashboardStatus,
        Key::DashboardStatusRunning,
        Key::DashboardStatusStopped,
        Key::DashboardStop,
        Key::DashboardSubmit,
        Key::DashboardSubmitted,
        Key::DashboardTitle,
        Key::DashboardTxidLookup,
        Key::DashboardTxs,
        Key::ExplorerBatches,
        Key::ExplorerCertificates,
        Key::ExplorerChannels,
        Key::ExplorerRoundDetail,
        Key::ExplorerRounds,
        Key::ExplorerShards,
        Key::ExplorerTitle,
        Key::ExplorerTransaction,
        Key::ExplorerTransactionDetail,
        Key::InspectChainId,
        Key::InspectClear,
        Key::InspectErrorEmpty,
        Key::InspectErrorEof,
        Key::InspectErrorFile,
        Key::InspectErrorInvalidChain,
        Key::InspectErrorInvalidHex,
        Key::InspectErrorInvalidTag,
        Key::InspectErrorInvalidVersion,
        Key::InspectErrorLimit,
        Key::InspectErrorPayloadMismatch,
        Key::InspectErrorShape,
        Key::InspectErrorTrailing,
        Key::InspectFieldAmount,
        Key::InspectFieldCode,
        Key::InspectFieldCodeLen,
        Key::InspectFieldContract,
        Key::InspectFieldData,
        Key::InspectFieldGasLimit,
        Key::InspectFieldInput,
        Key::InspectFieldTo,
        Key::InspectFieldValidator,
        Key::InspectFormatVersion,
        Key::InspectInputLabel,
        Key::InspectLoadFile,
        Key::InspectNav,
        Key::InspectNonce,
        Key::InspectPayload,
        Key::InspectResult,
        Key::InspectSenderPubkey,
        Key::InspectSignature,
        Key::InspectSignatureStageNote,
        Key::InspectSignatureStatus,
        Key::InspectSubmit,
        Key::InspectTitle,
        Key::InspectTxType,
        Key::InspectTxid,
        Key::InspectTypeBlob,
        Key::InspectTypeCall,
        Key::InspectTypeCreate,
        Key::InspectTypeStakeDeposit,
        Key::InspectTypeStakeWithdraw,
        Key::InspectTypeTransfer,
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
            Key::CommonEmpty => "common.empty",
            Key::CommonError => "common.error",
            Key::CommonLoading => "common.loading",
            Key::CommonOk => "common.ok",
            Key::CommonRetry => "common.retry",
            Key::CommonStageNote => "common.stage-note",
            Key::CommonUnavailable => "common.unavailable",
            Key::DashboardAddress => "dashboard.address",
            Key::DashboardBalance => "dashboard.balance",
            Key::DashboardBlocks => "dashboard.blocks",
            Key::DashboardCertificates => "dashboard.certificates",
            Key::DashboardChainId => "dashboard.chain-id",
            Key::DashboardCommittee => "dashboard.committee",
            Key::DashboardDevAllocation => "dashboard.dev-allocation",
            Key::DashboardDevAllocationNote => "dashboard.dev-allocation-note",
            Key::DashboardErrorAddressNetwork => "dashboard.error-address-network",
            Key::DashboardErrorChainMismatch => "dashboard.error-chain-mismatch",
            Key::DashboardErrorInvalidAddress => "dashboard.error-invalid-address",
            Key::DashboardErrorInvalidTxid => "dashboard.error-invalid-txid",
            Key::DashboardErrorNode => "dashboard.error-node",
            Key::DashboardErrorNotRunning => "dashboard.error-not-running",
            Key::DashboardErrorNothingSigned => "dashboard.error-nothing-signed",
            Key::DashboardGenesisHash => "dashboard.genesis-hash",
            Key::DashboardHistory => "dashboard.history",
            Key::DashboardReceipt => "dashboard.receipt",
            Key::DashboardReceiptGas => "dashboard.receipt-gas",
            Key::DashboardReceiptLogs => "dashboard.receipt-logs",
            Key::DashboardReceiptNotFound => "dashboard.receipt-not-found",
            Key::DashboardReceiptStatus => "dashboard.receipt-status",
            Key::DashboardRounds => "dashboard.rounds",
            Key::DashboardStageNote => "dashboard.stage-note",
            Key::DashboardStart => "dashboard.start",
            Key::DashboardStateLossWarning => "dashboard.state-loss-warning",
            Key::DashboardStateRoot => "dashboard.state-root",
            Key::DashboardStatus => "dashboard.status",
            Key::DashboardStatusRunning => "dashboard.status-running",
            Key::DashboardStatusStopped => "dashboard.status-stopped",
            Key::DashboardStop => "dashboard.stop",
            Key::DashboardSubmit => "dashboard.submit",
            Key::DashboardSubmitted => "dashboard.submitted",
            Key::DashboardTitle => "dashboard.title",
            Key::DashboardTxidLookup => "dashboard.txid-lookup",
            Key::DashboardTxs => "dashboard.txs",
            Key::ExplorerBatches => "explorer.batches",
            Key::ExplorerCertificates => "explorer.certificates",
            Key::ExplorerChannels => "explorer.channels",
            Key::ExplorerRoundDetail => "explorer.round-detail",
            Key::ExplorerRounds => "explorer.rounds",
            Key::ExplorerShards => "explorer.shards",
            Key::ExplorerTitle => "explorer.title",
            Key::ExplorerTransaction => "explorer.transaction",
            Key::ExplorerTransactionDetail => "explorer.transaction-detail",
            Key::InspectChainId => "inspect.chain-id",
            Key::InspectClear => "inspect.clear",
            Key::InspectErrorEmpty => "inspect.error-empty",
            Key::InspectErrorEof => "inspect.error-eof",
            Key::InspectErrorFile => "inspect.error-file",
            Key::InspectErrorInvalidChain => "inspect.error-invalid-chain",
            Key::InspectErrorInvalidHex => "inspect.error-invalid-hex",
            Key::InspectErrorInvalidTag => "inspect.error-invalid-tag",
            Key::InspectErrorInvalidVersion => "inspect.error-invalid-version",
            Key::InspectErrorLimit => "inspect.error-limit",
            Key::InspectErrorPayloadMismatch => "inspect.error-payload-mismatch",
            Key::InspectErrorShape => "inspect.error-shape",
            Key::InspectErrorTrailing => "inspect.error-trailing",
            Key::InspectFieldAmount => "inspect.field-amount",
            Key::InspectFieldCode => "inspect.field-code",
            Key::InspectFieldCodeLen => "inspect.field-code-len",
            Key::InspectFieldContract => "inspect.field-contract",
            Key::InspectFieldData => "inspect.field-data",
            Key::InspectFieldGasLimit => "inspect.field-gas-limit",
            Key::InspectFieldInput => "inspect.field-input",
            Key::InspectFieldTo => "inspect.field-to",
            Key::InspectFieldValidator => "inspect.field-validator",
            Key::InspectFormatVersion => "inspect.format-version",
            Key::InspectInputLabel => "inspect.input-label",
            Key::InspectLoadFile => "inspect.load-file",
            Key::InspectNav => "inspect.nav",
            Key::InspectNonce => "inspect.nonce",
            Key::InspectPayload => "inspect.payload",
            Key::InspectResult => "inspect.result",
            Key::InspectSenderPubkey => "inspect.sender-pubkey",
            Key::InspectSignature => "inspect.signature",
            Key::InspectSignatureStageNote => "inspect.signature-stage-note",
            Key::InspectSignatureStatus => "inspect.signature-status",
            Key::InspectSubmit => "inspect.submit",
            Key::InspectTitle => "inspect.title",
            Key::InspectTxType => "inspect.tx-type",
            Key::InspectTxid => "inspect.txid",
            Key::InspectTypeBlob => "inspect.type-blob",
            Key::InspectTypeCall => "inspect.type-call",
            Key::InspectTypeCreate => "inspect.type-create",
            Key::InspectTypeStakeDeposit => "inspect.type-stake-deposit",
            Key::InspectTypeStakeWithdraw => "inspect.type-stake-withdraw",
            Key::InspectTypeTransfer => "inspect.type-transfer",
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
    ("common.empty", "Nothing to show yet"),
    ("common.error", "Error"),
    ("common.loading", "Loading…"),
    ("common.ok", "OK"),
    ("common.retry", "Retry"),
    ("common.stage-note", "Appears in a later stage"),
    ("common.unavailable", "Unavailable"),
    ("dashboard.address", "Address (bech32)"),
    ("dashboard.balance", "Balance (base units)"),
    ("dashboard.blocks", "Blocks applied"),
    ("dashboard.certificates", "Certificates"),
    ("dashboard.chain-id", "Chain ID"),
    ("dashboard.committee", "Committee"),
    (
        "dashboard.dev-allocation",
        "Dev allocation (regtest fixture)",
    ),
    (
        "dashboard.dev-allocation-note",
        "A local dev allocation funds the selected wallet account; not network issuance",
    ),
    (
        "dashboard.error-address-network",
        "Address HRP does not match the local node network",
    ),
    (
        "dashboard.error-chain-mismatch",
        "Transaction chain_id does not match the local node",
    ),
    ("dashboard.error-invalid-address", "Invalid bech32 address"),
    ("dashboard.error-invalid-txid", "Invalid txid hex"),
    ("dashboard.error-node", "Local node error"),
    ("dashboard.error-not-running", "Start the local node first"),
    ("dashboard.error-nothing-signed", "Sign a transaction first"),
    ("dashboard.genesis-hash", "Genesis hash (verified)"),
    ("dashboard.history", "History (receipts by address)"),
    ("dashboard.receipt", "Receipt"),
    ("dashboard.receipt-gas", "gas_used"),
    ("dashboard.receipt-logs", "Logs"),
    ("dashboard.receipt-not-found", "No receipt for this txid"),
    ("dashboard.receipt-status", "Status"),
    ("dashboard.rounds", "DAG rounds"),
    (
        "dashboard.stage-note",
        "Rounds, certificates and committee appear in Stage 2/3",
    ),
    ("dashboard.start", "Start local node"),
    (
        "dashboard.state-loss-warning",
        "No persistence on Stage 1: stopping or closing the client discards regtest state",
    ),
    ("dashboard.state-root", "State root"),
    ("dashboard.status", "Status"),
    ("dashboard.status-running", "Running (in-process regtest)"),
    ("dashboard.status-stopped", "Stopped"),
    ("dashboard.stop", "Stop local node"),
    ("dashboard.submit", "Submit signed transaction"),
    (
        "dashboard.submitted",
        "Transaction submitted; receipt applied",
    ),
    ("dashboard.title", "Node Dashboard"),
    ("dashboard.txid-lookup", "Lookup receipt by txid (hex)"),
    ("dashboard.txs", "Transactions applied"),
    ("explorer.batches", "Batches"),
    ("explorer.certificates", "Certificates"),
    ("explorer.channels", "Channels"),
    ("explorer.round-detail", "Round detail"),
    ("explorer.rounds", "Rounds"),
    ("explorer.shards", "Shards"),
    ("explorer.title", "Explorer"),
    ("explorer.transaction", "Transaction"),
    ("explorer.transaction-detail", "Transaction detail"),
    ("inspect.chain-id", "Chain ID"),
    ("inspect.clear", "Clear"),
    ("inspect.error-empty", "Enter canonical transaction hex"),
    ("inspect.error-eof", "Truncated canonical bytes"),
    ("inspect.error-file", "Failed to read transaction file"),
    ("inspect.error-invalid-chain", "Invalid chain_id"),
    ("inspect.error-invalid-hex", "Invalid hex input"),
    (
        "inspect.error-invalid-tag",
        "Invalid transaction or payload tag",
    ),
    (
        "inspect.error-invalid-version",
        "Unsupported format version",
    ),
    ("inspect.error-limit", "Field length exceeds the limit"),
    (
        "inspect.error-payload-mismatch",
        "Payload tag does not match tx_type",
    ),
    ("inspect.error-shape", "Transaction shape validation failed"),
    ("inspect.error-trailing", "Unexpected trailing bytes"),
    ("inspect.field-amount", "Amount (base units)"),
    ("inspect.field-code", "Contract code (hex)"),
    ("inspect.field-code-len", "Code length (bytes)"),
    ("inspect.field-contract", "Contract key (SMT, hex)"),
    ("inspect.field-data", "Blob data (hex)"),
    ("inspect.field-gas-limit", "Gas limit"),
    ("inspect.field-input", "Call input (hex)"),
    ("inspect.field-to", "Recipient key (SMT, hex)"),
    ("inspect.field-validator", "Validator key (SMT, hex)"),
    ("inspect.format-version", "Format version"),
    ("inspect.input-label", "Canonical transaction bytes (hex)"),
    ("inspect.load-file", "Load file"),
    ("inspect.nav", "Inspect tx"),
    ("inspect.nonce", "Nonce"),
    ("inspect.payload", "Payload"),
    ("inspect.result", "Decoded transaction"),
    ("inspect.sender-pubkey", "Sender public key (hex)"),
    ("inspect.signature", "Signature (hex)"),
    (
        "inspect.signature-stage-note",
        "secp256k1 verification in the browser is not implemented on Stage 1 (UFC-181)",
    ),
    ("inspect.signature-status", "Signature verification"),
    ("inspect.submit", "Inspect"),
    ("inspect.title", "Transaction inspector"),
    ("inspect.tx-type", "Transaction type"),
    ("inspect.txid", "txid (blake3)"),
    ("inspect.type-blob", "Blob (DA — Stage 8)"),
    ("inspect.type-call", "Call contract"),
    ("inspect.type-create", "Create contract"),
    ("inspect.type-stake-deposit", "Stake deposit"),
    ("inspect.type-stake-withdraw", "Stake withdraw"),
    ("inspect.type-transfer", "Transfer"),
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
    ("common.empty", "Пока нечего показывать"),
    ("common.error", "Ошибка"),
    ("common.loading", "Загрузка…"),
    ("common.ok", "ОК"),
    ("common.retry", "Повторить"),
    ("common.stage-note", "Появится в следующей стадии"),
    ("common.unavailable", "Недоступно"),
    ("dashboard.address", "Адрес (bech32)"),
    ("dashboard.balance", "Баланс (базисные единицы)"),
    ("dashboard.blocks", "Применено блоков"),
    ("dashboard.certificates", "Сертификаты"),
    ("dashboard.chain-id", "Chain ID"),
    ("dashboard.committee", "Комитет"),
    (
        "dashboard.dev-allocation",
        "Dev-аллокация (регтест-фикстура)",
    ),
    (
        "dashboard.dev-allocation-note",
        "Локальная dev-аллокация финансирует выбранный аккаунт кошелька, это не эмиссия сети",
    ),
    (
        "dashboard.error-address-network",
        "HRP адреса не совпадает с сетью локальной ноды",
    ),
    (
        "dashboard.error-chain-mismatch",
        "chain_id транзакции не совпадает с локальной нодой",
    ),
    (
        "dashboard.error-invalid-address",
        "Некорректный bech32-адрес",
    ),
    ("dashboard.error-invalid-txid", "Некорректный hex txid"),
    ("dashboard.error-node", "Ошибка локальной ноды"),
    (
        "dashboard.error-not-running",
        "Сначала запустите локальную ноду",
    ),
    (
        "dashboard.error-nothing-signed",
        "Сначала подпишите транзакцию",
    ),
    ("dashboard.genesis-hash", "Хэш генезиса (проверен)"),
    ("dashboard.history", "История (receipt'ы по адресу)"),
    ("dashboard.receipt", "Receipt"),
    ("dashboard.receipt-gas", "gas_used"),
    ("dashboard.receipt-logs", "Логи"),
    (
        "dashboard.receipt-not-found",
        "Receipt для этого txid не найден",
    ),
    ("dashboard.receipt-status", "Статус"),
    ("dashboard.rounds", "DAG-раунды"),
    (
        "dashboard.stage-note",
        "Раунды, сертификаты и комитет появятся в Stage 2/3",
    ),
    ("dashboard.start", "Запустить локальную ноду"),
    (
        "dashboard.state-loss-warning",
        "Персистентности на Stage 1 нет: при остановке или закрытии клиента состояние регтеста теряется",
    ),
    ("dashboard.state-root", "Корень состояния"),
    ("dashboard.status", "Статус"),
    ("dashboard.status-running", "Работает (in-process regtest)"),
    ("dashboard.status-stopped", "Остановлена"),
    ("dashboard.stop", "Остановить локальную ноду"),
    ("dashboard.submit", "Отправить подписанную транзакцию"),
    (
        "dashboard.submitted",
        "Транзакция отправлена; receipt применён",
    ),
    ("dashboard.title", "Панель узла"),
    ("dashboard.txid-lookup", "Найти receipt по txid (hex)"),
    ("dashboard.txs", "Применено транзакций"),
    ("explorer.batches", "Батчи"),
    ("explorer.certificates", "Сертификаты"),
    ("explorer.channels", "Каналы"),
    ("explorer.round-detail", "Детали раунда"),
    ("explorer.rounds", "Раунды"),
    ("explorer.shards", "Шарды"),
    ("explorer.title", "Обозреватель"),
    ("explorer.transaction", "Транзакция"),
    ("explorer.transaction-detail", "Детали транзакции"),
    ("inspect.chain-id", "Chain ID"),
    ("inspect.clear", "Очистить"),
    (
        "inspect.error-empty",
        "Введите канонические байты транзакции (hex)",
    ),
    ("inspect.error-eof", "Канонические байты оборваны"),
    ("inspect.error-file", "Не удалось прочитать файл транзакции"),
    ("inspect.error-invalid-chain", "Некорректный chain_id"),
    ("inspect.error-invalid-hex", "Некорректный hex-ввод"),
    (
        "inspect.error-invalid-tag",
        "Некорректный тег транзакции или полезной нагрузки",
    ),
    (
        "inspect.error-invalid-version",
        "Неподдерживаемая версия формата",
    ),
    ("inspect.error-limit", "Длина поля превышает предел"),
    (
        "inspect.error-payload-mismatch",
        "Тег полезной нагрузки не совпадает с tx_type",
    ),
    ("inspect.error-shape", "Проверка формы транзакции не прошла"),
    ("inspect.error-trailing", "Лишние байты в конце"),
    ("inspect.field-amount", "Сумма (базисные единицы)"),
    ("inspect.field-code", "Байткод контракта (hex)"),
    ("inspect.field-code-len", "Длина байткода (байт)"),
    ("inspect.field-contract", "Ключ контракта (SMT, hex)"),
    ("inspect.field-data", "Данные blob (hex)"),
    ("inspect.field-gas-limit", "Лимит gas"),
    ("inspect.field-input", "Вход вызова (hex)"),
    ("inspect.field-to", "Ключ получателя (SMT, hex)"),
    ("inspect.field-validator", "Ключ валидатора (SMT, hex)"),
    ("inspect.format-version", "Версия формата"),
    ("inspect.input-label", "Канонические байты транзакции (hex)"),
    ("inspect.load-file", "Загрузить файл"),
    ("inspect.nav", "Инспектор tx"),
    ("inspect.nonce", "Nonce"),
    ("inspect.payload", "Полезная нагрузка"),
    ("inspect.result", "Разобранная транзакция"),
    ("inspect.sender-pubkey", "Публичный ключ отправителя (hex)"),
    ("inspect.signature", "Подпись (hex)"),
    (
        "inspect.signature-stage-note",
        "Проверка secp256k1 в браузере не реализована на Stage 1 (UFC-181)",
    ),
    ("inspect.signature-status", "Проверка подписи"),
    ("inspect.submit", "Разобрать"),
    ("inspect.title", "Инспектор транзакций"),
    ("inspect.tx-type", "Тип транзакции"),
    ("inspect.txid", "txid (blake3)"),
    ("inspect.type-blob", "Blob (DA — Stage 8)"),
    ("inspect.type-call", "Вызов контракта"),
    ("inspect.type-create", "Создание контракта"),
    ("inspect.type-stake-deposit", "Депозит стейка"),
    ("inspect.type-stake-withdraw", "Вывод стейка"),
    ("inspect.type-transfer", "Перевод"),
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
    ("common.empty", "暂无内容"),
    ("common.error", "错误"),
    ("common.loading", "加载中…"),
    ("common.ok", "确定"),
    ("common.retry", "重试"),
    ("common.stage-note", "将在后续阶段推出"),
    ("common.unavailable", "不可用"),
    ("dashboard.address", "地址 (bech32)"),
    ("dashboard.balance", "余额（基本单位）"),
    ("dashboard.blocks", "已应用区块"),
    ("dashboard.certificates", "证书"),
    ("dashboard.chain-id", "Chain ID"),
    ("dashboard.committee", "委员会"),
    ("dashboard.dev-allocation", "开发分配（regtest 固定装置）"),
    (
        "dashboard.dev-allocation-note",
        "本地开发分配为所选钱包账户提供资金，并非网络发行",
    ),
    (
        "dashboard.error-address-network",
        "地址的 HRP 与本地节点网络不匹配",
    ),
    (
        "dashboard.error-chain-mismatch",
        "交易的 chain_id 与本地节点不匹配",
    ),
    ("dashboard.error-invalid-address", "bech32 地址无效"),
    ("dashboard.error-invalid-txid", "txid hex 无效"),
    ("dashboard.error-node", "本地节点错误"),
    ("dashboard.error-not-running", "请先启动本地节点"),
    ("dashboard.error-nothing-signed", "请先签署交易"),
    ("dashboard.genesis-hash", "创世哈希（已校验）"),
    ("dashboard.history", "历史（按地址的 receipt）"),
    ("dashboard.receipt", "Receipt"),
    ("dashboard.receipt-gas", "gas_used"),
    ("dashboard.receipt-logs", "日志"),
    ("dashboard.receipt-not-found", "未找到该 txid 的 receipt"),
    ("dashboard.receipt-status", "状态"),
    ("dashboard.rounds", "DAG 轮次"),
    (
        "dashboard.stage-note",
        "轮次、证书和委员会将在阶段 2/3 出现",
    ),
    ("dashboard.start", "启动本地节点"),
    (
        "dashboard.state-loss-warning",
        "阶段 1 无持久化：停止或关闭客户端将丢失 regtest 状态",
    ),
    ("dashboard.state-root", "状态根"),
    ("dashboard.status", "状态"),
    ("dashboard.status-running", "运行中（进程内 regtest）"),
    ("dashboard.status-stopped", "已停止"),
    ("dashboard.stop", "停止本地节点"),
    ("dashboard.submit", "提交已签名交易"),
    ("dashboard.submitted", "交易已提交；receipt 已应用"),
    ("dashboard.title", "节点面板"),
    ("dashboard.txid-lookup", "按 txid 查询 receipt（hex）"),
    ("dashboard.txs", "已应用交易"),
    ("explorer.batches", "批次"),
    ("explorer.certificates", "证书"),
    ("explorer.channels", "通道"),
    ("explorer.round-detail", "轮次详情"),
    ("explorer.rounds", "轮次"),
    ("explorer.shards", "分片"),
    ("explorer.title", "区块浏览器"),
    ("explorer.transaction", "交易"),
    ("explorer.transaction-detail", "交易详情"),
    ("inspect.chain-id", "Chain ID"),
    ("inspect.clear", "清空"),
    ("inspect.error-empty", "请输入规范交易字节（hex）"),
    ("inspect.error-eof", "规范字节被截断"),
    ("inspect.error-file", "读取交易文件失败"),
    ("inspect.error-invalid-chain", "chain_id 无效"),
    ("inspect.error-invalid-hex", "hex 输入无效"),
    ("inspect.error-invalid-tag", "交易或载荷标签无效"),
    ("inspect.error-invalid-version", "不支持的格式版本"),
    ("inspect.error-limit", "字段长度超出限制"),
    (
        "inspect.error-payload-mismatch",
        "载荷标签与 tx_type 不匹配",
    ),
    ("inspect.error-shape", "交易结构校验失败"),
    ("inspect.error-trailing", "末尾存在多余字节"),
    ("inspect.field-amount", "金额（基本单位）"),
    ("inspect.field-code", "合约字节码（hex）"),
    ("inspect.field-code-len", "字节码长度（字节）"),
    ("inspect.field-contract", "合约密钥（SMT，hex）"),
    ("inspect.field-data", "Blob 数据（hex）"),
    ("inspect.field-gas-limit", "Gas 上限"),
    ("inspect.field-input", "调用输入（hex）"),
    ("inspect.field-to", "接收方密钥（SMT，hex）"),
    ("inspect.field-validator", "验证者密钥（SMT，hex）"),
    ("inspect.format-version", "格式版本"),
    ("inspect.input-label", "规范交易字节（hex）"),
    ("inspect.load-file", "加载文件"),
    ("inspect.nav", "交易解析"),
    ("inspect.nonce", "Nonce"),
    ("inspect.payload", "有效载荷"),
    ("inspect.result", "已解析的交易"),
    ("inspect.sender-pubkey", "发送方公钥（hex）"),
    ("inspect.signature", "签名（hex）"),
    (
        "inspect.signature-stage-note",
        "浏览器中的 secp256k1 验证在阶段 1 尚未实现（UFC-181）",
    ),
    ("inspect.signature-status", "签名验证"),
    ("inspect.submit", "解析"),
    ("inspect.title", "交易检查器"),
    ("inspect.tx-type", "交易类型"),
    ("inspect.txid", "txid (blake3)"),
    ("inspect.type-blob", "Blob（DA — 阶段 8）"),
    ("inspect.type-call", "调用合约"),
    ("inspect.type-create", "创建合约"),
    ("inspect.type-stake-deposit", "质押存入"),
    ("inspect.type-stake-withdraw", "质押提取"),
    ("inspect.type-transfer", "转账"),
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
