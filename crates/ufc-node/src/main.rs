//! Точка входа узла UltraFasterCoin.
//!
//! Логирование инициализируется в `ufc_node::init_tracing` — единая точка
//! для всего процесса. Остальные подсистемы появятся в следующих промптах.

fn main() {
    ufc_node::init_tracing();
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        "ufc-node skeleton started"
    );
}
