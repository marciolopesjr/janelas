use serde::Deserialize;
use std::fs;
use anyhow::{Result, Context};

#[derive(Debug, Deserialize)]
pub struct Config {
    pub appearance: AppearanceConfig,
    pub keyboard: KeyboardConfig,
}

#[derive(Debug, Deserialize)]
pub struct AppearanceConfig {
    pub border_width: u16,
    pub color_focused: String,   // Ex: "#4c7899"
    pub color_unfocused: String, // Ex: "#333333"
}

#[derive(Debug, Deserialize)]
pub struct KeyboardConfig {
    pub modifier: String, // "Mod4" ou "Mod1"
    pub terminal: String, // Comando para abrir terminal
}

impl Config {
    pub fn default() -> Self {
        Self {
            appearance: AppearanceConfig {
                border_width: 2,
                color_focused: "4c7899".into(),
                color_unfocused: "333333".into(),
            },
            keyboard: KeyboardConfig {
                modifier: "Mod4".into(),
                terminal: "xterm".into(),
            },
        }
    }

    pub fn load() -> Self {
        let config_path = "janelas.toml";
        match fs::read_to_string(config_path) {
            Ok(content) => {
                match toml::from_str::<Config>(&content) {
                    Ok(config) => config,
                    Err(e) => {
                        eprintln!("Erro ao ler config (usando default): {}", e);
                        Self::default()
                    }
                }
            }
            Err(_) => {
                // Se não existir, tenta criar um default para facilitar a vida do usuário
                let default = Self::default();
                let _ = fs::write(config_path, 
                    "#[appearance]\n\
                     border_width = 2\n\
                     color_focused = \"4c7899\"\n\
                     color_unfocused = \"333333\"\n\n\
                     #[keyboard]\n\
                     modifier = \"Mod4\"\n\
                     terminal = \"xterm\"");
                default
            }
        }
    }

    pub fn color_focused(&self) -> u32 {
        u32::from_str_radix(&self.appearance.color_focused, 16).unwrap_or(0x4c7899)
    }

    pub fn color_unfocused(&self) -> u32 {
        u32::from_str_radix(&self.appearance.color_unfocused, 16).unwrap_or(0x333333)
    }
}
