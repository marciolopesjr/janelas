# Janelas 🪟

> **"Computadores podem ser confiáveis e rápidos novamente. Mas isso não vai acontecer em sistemas fechados e muito menos pelas mãos de empresas privadas. Este projeto faz parte de um novo OS baseado em Linux que estou desenvolvendo para atingir esse objetivo."**

Janelas é um gerenciador de janelas (*tiling window manager*) para X11, escrito 100% em Rust. Ele foca em performance extrema, confiabilidade e controle total do usuário sobre sua interface.

---

[Português](#português-br) | [English](#english)

---

## Português (BR)

### 🧠 A Filosofia
O **Janelas** não é apenas mais um clone do i3. Ele é um componente fundamental de uma visão maior: retomar a soberania sobre a computação pessoal. Enquanto sistemas modernos se tornam pesados e opacos, o Janelas utiliza a segurança de memória do Rust e um modelo de árvore Arena para garantir que seu gerenciador nunca falhe, nunca trave e responda instantaneamente a cada comando.

### ✨ Funcionalidades
- **Tiling Dinâmico**: Gerenciamento automático de espaço com divisões horizontais e verticais.
- **Quick-Term Integrado**: Terminal flutuante de acesso ultra-rápido (otimizado para Kitty) via `Mod + F12`.
- **Configuração Simples**: Personalização via arquivo `janelas.toml` (Cores, bordas e atalhos).
- **Segurança Rust**: Ausência de *race conditions* no gerenciamento da árvore de janelas.

### 🚀 Instalação Rápida
1. **Dependências**: `libx11-dev`, `libxcb`, `kitty` (para o Quick-Term).
2. **Compilar**:
   ```bash
   cargo build --release
   ```
3. **Executar**: Adicione `exec /caminho/para/janelas` ao seu `.xinitrc`.

### ⌨️ Atalhos Padrão
- `Mod + Enter`: Abrir Terminal
- `Mod + F12`: Alternar Quick-Term
- `Mod + Shift + Q`: Fechar Janela Focada

---

## English

### 🧠 The Philosophy
**Janelas** is more than just another i3 clone. It is a core component of a larger vision: reclaiming sovereignty over personal computing. While modern systems grow heavy and opaque, Janelas leverages Rust's memory safety and an Arena tree model to ensure your window manager never fails, never lags, and responds instantly to every command.

### ✨ Features
- **Dynamic Tiling**: Automatic space management with horizontal and vertical splits.
- **Integrated Quick-Term**: Ultra-fast access floating terminal (optimized for Kitty) via `Mod + F12`.
- **Simple Configuration**: Customizable through `janelas.toml` (Colors, borders, and shortcuts).
- **Rust Safety**: Zero race conditions in window tree management.

### 🚀 Quick Start
1. **Prerequisites**: `libx11-dev`, `libxcb`, `kitty` (for Quick-Term).
2. **Build**:
   ```bash
   cargo build --release
   ```
3. **Run**: Add `exec /path/to/janelas` to your `.xinitrc`.

### 📄 Licença / License
Distributed under the MIT License. See `LICENSE` for more information.
