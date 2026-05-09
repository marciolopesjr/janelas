use anyhow::{Context, Result};
use tracing::{error, info};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    ChangeWindowAttributesAux, ConnectionExt, EventMask, GrabMode,
    InputFocus, MapRequestEvent, Screen, Window,
};
use x11rb::protocol::Event;

mod tree;
mod config;

use tree::{Layout, NodeId, NodeType, Rect, Tree};
use config::Config;

fn become_window_manager(conn: &impl Connection, screen: &Screen, config: &Config) -> Result<()> {
    let change = ChangeWindowAttributesAux::default()
        .event_mask(EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY);

    conn.change_window_attributes(screen.root, &change)?
        .check()
        .context("Outro gerenciador de janelas já está em execução")?;

    let mod_mask = if config.keyboard.modifier == "Mod1" {
        x11rb::protocol::xproto::ModMask::M1
    } else {
        x11rb::protocol::xproto::ModMask::M4
    };

    // Shift + Q: Fechar
    conn.grab_key(false, screen.root, mod_mask | x11rb::protocol::xproto::ModMask::SHIFT, 24, GrabMode::ASYNC, GrabMode::ASYNC)?;
    // Enter: Terminal normal
    conn.grab_key(false, screen.root, mod_mask, 36, GrabMode::ASYNC, GrabMode::ASYNC)?;
    
    // F12: Quick Terminal (Kitty) - Keycode 96
    conn.grab_key(false, screen.root, mod_mask, 96, GrabMode::ASYNC, GrabMode::ASYNC)?;

    Ok(())
}

fn set_window_focus(conn: &impl Connection, tree: &mut Tree, window: Window, config: &Config) -> Result<()> {
    if let Some(node_id) = tree.get_node_by_window_id(window) {
        if let Some(old_win) = tree.get_focused_window_id() {
            let _ = conn.change_window_attributes(
                old_win,
                &ChangeWindowAttributesAux::default().border_pixel(config.color_unfocused()),
            );
        }
        tree.set_focus(node_id);
        let _ = conn.change_window_attributes(
            window,
            &ChangeWindowAttributesAux::default().border_pixel(config.color_focused()),
        );
        conn.set_input_focus(InputFocus::POINTER_ROOT, window, x11rb::CURRENT_TIME)?;
    }
    Ok(())
}

fn render_tree(conn: &impl Connection, tree: &Tree, node_id: NodeId, config: &Config) -> Result<()> {
    if let Some(node) = tree.get_node(node_id) {
        if let NodeType::Window { window_id, is_floating } = node.node_type {
            let r = node.geometry;
            let mut values = x11rb::protocol::xproto::ConfigureWindowAux::default()
                .x(r.x as i32)
                .y(r.y as i32)
                .width(r.width as u32)
                .height(r.height as u32)
                .border_width(config.appearance.border_width as u32);
            
            // Se for flutuante (Scratchpad), garantimos que fique no topo
            if is_floating {
                values = values.stack_mode(x11rb::protocol::xproto::StackMode::ABOVE);
            }

            conn.configure_window(window_id, &values)?;
        }
        for &child_id in &node.children {
            render_tree(conn, tree, child_id, config)?;
        }
    }
    Ok(())
}

fn toggle_scratchpad(conn: &impl Connection, tree: &mut Tree, current_workspace: NodeId, config: &Config) -> Result<()> {
    let scratchpad_id = tree.scratchpad_id;
    
    // Se houver algo no scratchpad, traz para o workspace atual ou esconde
    let scratch_node_id = {
        let scratch_node = tree.get_node(scratchpad_id).context("No scratchpad node")?;
        scratch_node.children.first().copied()
    };

    if let Some(node_id) = scratch_node_id {
        let window_id = match tree.get_node(node_id).unwrap().node_type {
            NodeType::Window { window_id, .. } => window_id,
            _ => return Ok(()),
        };

        // Se o pai for o scratchpad, move para o workspace
        if tree.get_node(node_id).unwrap().parent == Some(scratchpad_id) {
            tree.move_node(node_id, current_workspace);
            
            // Centraliza o terminal Kitty flutuante
            let ws_rect = tree.get_node(current_workspace).unwrap().geometry;
            let width = (ws_rect.width as f32 * 0.8) as u16;
            let height = (ws_rect.height as f32 * 0.8) as u16;
            let x = ws_rect.x + ((ws_rect.width - width) / 2) as i16;
            let y = ws_rect.y + ((ws_rect.height - height) / 2) as i16;
            
            tree.set_geometry(node_id, Rect { x, y, width, height });
            
            conn.map_window(window_id)?;
            set_window_focus(conn, tree, window_id, config)?;
        } else {
            // Se já estiver no workspace, esconde de volta no scratchpad
            tree.move_node(node_id, scratchpad_id);
            conn.unmap_window(window_id)?;
        }
        render_tree(conn, tree, tree.root_id, config)?;
    } else {
        // Se o scratchpad estiver vazio, abre um novo Kitty com classe especial
        let _ = std::process::Command::new("kitty")
            .arg("--class")
            .arg("quickterm")
            .spawn();
    }
    
    Ok(())
}

fn handle_map_request(
    conn: &impl Connection,
    event: &MapRequestEvent,
    tree: &mut Tree,
    current_workspace: NodeId,
    config: &Config,
) -> Result<()> {
    // Tenta ler a classe da janela para identificar o QuickTerm
    let mut is_quickterm = false;
    if let Ok(reply) = conn.get_property(false, event.window, x11rb::protocol::xproto::AtomEnum::WM_CLASS, x11rb::protocol::xproto::AtomEnum::STRING, 0, 1024)?.reply() {
        let class = String::from_utf8_lossy(&reply.value);
        if class.contains("quickterm") {
            is_quickterm = true;
        }
    }

    if is_quickterm {
        // Adiciona ao scratchpad inicialmente e não mapeia (fica oculto)
        let node_id = tree.add_child(tree.scratchpad_id, NodeType::Window { window_id: event.window, is_floating: true }).unwrap();
        info!("QuickTerm registrado no scratchpad: {}", event.window);
        // Não chamamos conn.map_window aqui, o toggle_scratchpad fará isso
    } else {
        tree.add_child(current_workspace, NodeType::Window { window_id: event.window, is_floating: false });
        conn.map_window(event.window)?;
        render_tree(conn, tree, tree.root_id, config)?;
        set_window_focus(conn, tree, event.window, config)?;
    }
    
    conn.flush()?;
    Ok(())
}

fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let config = Config::load();
    let (conn, screen_num) = x11rb::connect(None).context("Falha ao conectar ao servidor X11")?;
    let screen = &conn.setup().roots[screen_num];

    become_window_manager(&conn, screen, &config)?;

    let mut wm_tree = Tree::new();
    let screen_rect = Rect { x: 0, y: 0, width: screen.width_in_pixels, height: screen.height_in_pixels };
    let output_id = wm_tree.add_child(wm_tree.root_id, NodeType::Output { name: "Primary".into() }).unwrap();
    wm_tree.set_geometry(output_id, screen_rect);
    let current_workspace = wm_tree.add_child(output_id, NodeType::Workspace { name: "1".into(), layout: Layout::SplitH }).unwrap();
    wm_tree.set_geometry(current_workspace, screen_rect);

    loop {
        conn.flush()?;
        match conn.wait_for_event() {
            Ok(event) => {
                match event {
                    Event::MapRequest(e) => {
                        let _ = handle_map_request(&conn, &e, &mut wm_tree, current_workspace, &config);
                    }
                    Event::DestroyNotify(e) => {
                        if let Some(node_id) = wm_tree.get_node_by_window_id(e.window) {
                            wm_tree.remove_node(node_id);
                            let _ = render_tree(&conn, &wm_tree, wm_tree.root_id, &config);
                        }
                    }
                    Event::KeyPress(e) => {
                        match e.detail {
                            24 => { // Mod+Shift+Q
                                if let Some(win) = wm_tree.get_focused_window_id() {
                                    conn.destroy_window(win)?;
                                }
                            }
                            36 => { // Mod+Enter
                                let _ = std::process::Command::new(&config.keyboard.terminal).spawn();
                            }
                            96 => { // Mod+F12: QuickTerm toggle
                                let _ = toggle_scratchpad(&conn, &mut wm_tree, current_workspace, &config);
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            Err(e) => { break; }
        }
    }
    Ok(())
}
