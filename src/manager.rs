use anyhow::{Context, Result};
use tracing::{error, info};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    ChangeWindowAttributesAux, ConnectionExt, EventMask, GrabMode,
    InputFocus, MapRequestEvent, Screen, Window,
};
use x11rb::protocol::Event;

use crate::tree::{Layout, NodeId, NodeType, Rect, Tree};
use crate::config::Config;

pub struct WindowManager<C: Connection> {
    conn: C,
    tree: Tree,
    config: Config,
    screen_num: usize,
    current_workspace_id: NodeId,
}

impl<C: Connection> WindowManager<C> {
    pub fn new(conn: C, screen_num: usize, config: Config) -> Result<Self> {
        let mut tree = Tree::new();
        let screen = &conn.setup().roots[screen_num];
        let screen_rect = Rect {
            x: 0,
            y: 0,
            width: screen.width_in_pixels,
            height: screen.height_in_pixels,
        };

        // Setup inicial da árvore
        let output_id = tree.add_child(
            tree.root_id,
            NodeType::Output { name: "Primary".into() },
        ).context("Falha ao criar output")?;
        tree.set_geometry(output_id, screen_rect);

        let workspace_id = tree.add_child(
            output_id,
            NodeType::Workspace { name: "1".into(), layout: Layout::SplitH },
        ).context("Falha ao criar workspace")?;
        tree.set_geometry(workspace_id, screen_rect);

        Ok(Self {
            conn,
            tree,
            config,
            screen_num,
            current_workspace_id: workspace_id,
        })
    }

    pub fn init(&self) -> Result<()> {
        let screen = &self.conn.setup().roots[self.screen_num];
        
        // Registrar eventos na root window
        let change = ChangeWindowAttributesAux::default()
            .event_mask(EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY);

        self.conn.change_window_attributes(screen.root, &change)?
            .check()
            .context("Outro gerenciador de janelas já está em execução")?;

        // Registrar atalhos
        self.grab_keys(screen.root)?;
        
        Ok(())
    }

    fn grab_keys(&self, root: Window) -> Result<()> {
        let mod_mask = if self.config.keyboard.modifier == "Mod1" {
            x11rb::protocol::xproto::ModMask::M1
        } else {
            x11rb::protocol::xproto::ModMask::M4
        };

        // Atalhos padrão
        self.conn.grab_key(false, root, mod_mask | x11rb::protocol::xproto::ModMask::SHIFT, 24, GrabMode::ASYNC, GrabMode::ASYNC)?;
        self.conn.grab_key(false, root, mod_mask, 36, GrabMode::ASYNC, GrabMode::ASYNC)?;
        self.conn.grab_key(false, root, mod_mask, 96, GrabMode::ASYNC, GrabMode::ASYNC)?;

        Ok(())
    }

    pub fn run(&mut self) -> Result<()> {
        loop {
            self.conn.flush()?;
            match self.conn.wait_for_event() {
                Ok(event) => {
                    if let Err(e) = self.handle_event(event) {
                        error!("Erro ao processar evento: {}", e);
                    }
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    fn handle_event(&mut self, event: Event) -> Result<()> {
        match event {
            Event::MapRequest(e) => self.handle_map_request(e),
            Event::DestroyNotify(e) => self.handle_destroy_notify(e.window),
            Event::KeyPress(e) => self.handle_key_press(e.detail),
            Event::ButtonPress(e) => {
                if e.detail == 1 {
                    self.set_focus(e.event)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn handle_map_request(&mut self, event: MapRequestEvent) -> Result<()> {
        let mut is_quickterm = false;
        if let Ok(reply) = self.conn.get_property(false, event.window, x11rb::protocol::xproto::AtomEnum::WM_CLASS, x11rb::protocol::xproto::AtomEnum::STRING, 0, 1024)?.reply() {
            let class = String::from_utf8_lossy(&reply.value);
            if class.contains("quickterm") {
                is_quickterm = true;
            }
        }

        if is_quickterm {
            self.tree.add_child(self.tree.scratchpad_id, NodeType::Window { window_id: event.window, is_floating: true });
            info!("QuickTerm registrado no scratchpad");
        } else {
            self.tree.add_child(self.current_workspace_id, NodeType::Window { window_id: event.window, is_floating: false });
            self.conn.change_window_attributes(event.window, &ChangeWindowAttributesAux::default().border_pixel(self.config.color_unfocused()))?;
            self.conn.map_window(event.window)?;
            self.render()?;
            self.set_focus(event.window)?;
        }
        Ok(())
    }

    fn handle_destroy_notify(&mut self, window: Window) -> Result<()> {
        if let Some(node_id) = self.tree.get_node_by_window_id(window) {
            self.tree.remove_node(node_id);
            self.render()?;
        }
        Ok(())
    }

    fn handle_key_press(&mut self, keycode: u8) -> Result<()> {
        match keycode {
            24 => { // Mod+Shift+Q
                if let Some(win) = self.tree.get_focused_window_id() {
                    self.conn.destroy_window(win)?;
                }
            }
            36 => { // Mod+Enter
                let _ = std::process::Command::new(&self.config.keyboard.terminal).spawn();
            }
            96 => { // Mod+F12
                self.toggle_quickterm()?;
            }
            _ => {}
        }
        Ok(())
    }

    fn set_focus(&mut self, window: Window) -> Result<()> {
        if let Some(node_id) = self.tree.get_node_by_window_id(window) {
            if let Some(old_win) = self.tree.get_focused_window_id() {
                let _ = self.conn.change_window_attributes(old_win, &ChangeWindowAttributesAux::default().border_pixel(self.config.color_unfocused()));
            }
            self.tree.set_focus(node_id);
            self.conn.change_window_attributes(window, &ChangeWindowAttributesAux::default().border_pixel(self.config.color_focused()))?;
            self.conn.set_input_focus(InputFocus::POINTER_ROOT, window, x11rb::CURRENT_TIME)?;
        }
        Ok(())
    }

    fn toggle_quickterm(&mut self) -> Result<()> {
        let scratchpad_id = self.tree.scratchpad_id;
        let scratch_node_id = {
            let scratch_node = self.tree.get_node(scratchpad_id).context("No scratchpad node")?;
            scratch_node.children.first().copied()
        };

        if let Some(node_id) = scratch_node_id {
            let window_id = match self.tree.get_node(node_id).unwrap().node_type {
                NodeType::Window { window_id, .. } => window_id,
                _ => return Ok(()),
            };

            if self.tree.get_node(node_id).unwrap().parent == Some(scratchpad_id) {
                self.tree.move_node(node_id, self.current_workspace_id);
                let ws_rect = self.tree.get_node(self.current_workspace_id).unwrap().geometry;
                let width = (ws_rect.width as f32 * 0.8) as u16;
                let height = (ws_rect.height as f32 * 0.8) as u16;
                let x = ws_rect.x + ((ws_rect.width - width) / 2) as i16;
                let y = ws_rect.y + ((ws_rect.height - height) / 2) as i16;
                self.tree.set_geometry(node_id, Rect { x, y, width, height });
                self.conn.map_window(window_id)?;
                self.set_focus(window_id)?;
            } else {
                self.tree.move_node(node_id, scratchpad_id);
                self.conn.unmap_window(window_id)?;
            }
            self.render()?;
        } else {
            let _ = std::process::Command::new("kitty").arg("--class").arg("quickterm").spawn();
        }
        Ok(())
    }

    fn render(&self) -> Result<()> {
        self.render_recursive(self.tree.root_id)
    }

    fn render_recursive(&self, node_id: NodeId) -> Result<()> {
        if let Some(node) = self.tree.get_node(node_id) {
            if let NodeType::Window { window_id, is_floating } = node.node_type {
                let r = node.geometry;
                let mut values = x11rb::protocol::xproto::ConfigureWindowAux::default()
                    .x(r.x as i32)
                    .y(r.y as i32)
                    .width(r.width as u32)
                    .height(r.height as u32)
                    .border_width(self.config.appearance.border_width as u32);
                
                if is_floating {
                    values = values.stack_mode(x11rb::protocol::xproto::StackMode::ABOVE);
                }
                self.conn.configure_window(window_id, &values)?;
            }
            for &child_id in &node.children {
                self.render_recursive(child_id)?;
            }
        }
        Ok(())
    }
}
