use anyhow::{Context, Result};
use tracing::info;

mod tree;
mod config;
mod manager;

use config::Config;
use manager::WindowManager;

fn main() -> Result<()> {
    // Inicializa logs
    tracing_subscriber::fmt::init();
    
    // Carrega configuração
    let config = Config::load();
    info!("Janelas iniciado com sucesso.");

    // Conecta ao X11
    let (conn, screen_num) = x11rb::connect(None)
        .context("Falha ao conectar ao servidor X11")?;

    // Inicializa o Gerenciador de Janelas
    let mut wm = WindowManager::new(conn, screen_num, config)?;
    
    // Configura o ambiente (event masks, key grabs)
    wm.init()?;

    // Entra no loop principal de eventos
    wm.run()
}
