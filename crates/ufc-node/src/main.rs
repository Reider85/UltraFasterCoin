//! Точка входа узла UltraFasterCoin.
//!
//! Логирование инициализируется в `ufc_node::init_tracing` — единая точка
//! для всего процесса. Перед запуском подсистем проверяется генезис.

fn main() {
    ufc_node::init_tracing();

    if let Err(error) = ufc_node::genesis::verify_startup_genesis() {
        tracing::error!(%error, "genesis verification failed");
        std::process::exit(1);
    }

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        "ufc-node skeleton started"
    );
}
