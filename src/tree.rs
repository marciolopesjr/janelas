use std::collections::HashMap;

/// Identificador único para nós na árvore.
pub type NodeId = usize;
/// Identificador de janela do X11.
pub type WindowId = u32;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i16,
    pub y: i16,
    pub width: u16,
    pub height: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    SplitH, // Horizontal (split windows side-by-side)
    SplitV, // Vertical (split windows top-to-bottom)
    Tabbed,
    Stacked,
}

#[derive(Debug, Clone)]
pub enum NodeType {
    Root,
    Output { name: String },
    Workspace { name: String, layout: Layout },
    Container { layout: Layout },
    Window { window_id: WindowId, is_floating: bool },
    Scratchpad,
}

#[derive(Debug)]
pub struct Node {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub node_type: NodeType,
    pub geometry: Rect,
}

impl Node {
    pub fn new(id: NodeId, node_type: NodeType) -> Self {
        Self {
            id,
            parent: None,
            children: Vec::new(),
            node_type,
            geometry: Rect::default(),
        }
    }

    pub fn get_layout(&self) -> Layout {
        match self.node_type {
            NodeType::Workspace { layout, .. } => layout,
            NodeType::Container { layout, .. } => layout,
            _ => Layout::SplitH, // Default
        }
    }
}

/// A Árvore de janelas que gerencia todos os nós (monitores, workspaces e janelas).
/// Utiliza um modelo baseado em Arena (Vec) para facilitar o borrow checker em Rust.
#[derive(Debug)]
pub struct Tree {
    nodes: Vec<Option<Node>>,
    pub root_id: NodeId,
    pub scratchpad_id: NodeId,
    pub focused_node_id: Option<NodeId>,
    next_id: NodeId,
    window_map: HashMap<WindowId, NodeId>, // Acesso rápido a nós de janela
}

impl Tree {
    pub fn new() -> Self {
        let mut tree = Self {
            nodes: Vec::new(),
            root_id: 0,
            scratchpad_id: 0,
            focused_node_id: None,
            next_id: 0,
            window_map: HashMap::new(),
        };

        // Cria o nó Root e Scratchpad imediatamente
        tree.root_id = tree.insert_node(NodeType::Root);
        tree.scratchpad_id = tree.insert_node(NodeType::Scratchpad);
        tree
    }

    /// Insere um novo nó na árvore (desconectado por padrão).
    fn insert_node(&mut self, node_type: NodeType) -> NodeId {
        let id = self.next_id;
        self.next_id += 1;
        
        // Se for uma janela, registra no mapa para acesso rápido (O(1))
        if let NodeType::Window { window_id, .. } = node_type {
            self.window_map.insert(window_id, id);
        }

        let node = Node::new(id, node_type);
        if id >= self.nodes.len() {
            self.nodes.push(Some(node));
        } else {
            self.nodes[id] = Some(node);
        }
        
        id
    }

    /// Adiciona um nó filho a um nó pai.
    pub fn add_child(&mut self, parent_id: NodeId, node_type: NodeType) -> Option<NodeId> {
        if self.nodes.get(parent_id)?.is_none() {
            return None;
        }

        let child_id = self.insert_node(node_type);
        
        // Configura o parent do filho
        if let Some(Some(child_node)) = self.nodes.get_mut(child_id) {
            child_node.parent = Some(parent_id);
        }

        // Adiciona à lista de filhos do pai
        if let Some(Some(parent_node)) = self.nodes.get_mut(parent_id) {
            parent_node.children.push(child_id);
        }

        // Recalcula o layout a partir do pai
        self.recalculate_layout(parent_id);

        Some(child_id)
    }

    /// Move um nó de um pai para outro (útil para scratchpad)
    pub fn move_node(&mut self, node_id: NodeId, new_parent_id: NodeId) {
        let old_parent_id = if let Some(Some(node)) = self.nodes.get(node_id) {
            node.parent
        } else {
            return;
        };

        if let Some(op_id) = old_parent_id {
            if let Some(Some(old_parent)) = self.nodes.get_mut(op_id) {
                old_parent.children.retain(|&c| c != node_id);
            }
            self.recalculate_layout(op_id);
        }

        if let Some(Some(node)) = self.nodes.get_mut(node_id) {
            node.parent = Some(new_parent_id);
        }

        if let Some(Some(new_parent)) = self.nodes.get_mut(new_parent_id) {
            new_parent.children.push(node_id);
        }
        self.recalculate_layout(new_parent_id);
    }

    /// Recalcula a geometria de todos os filhos de um nó baseado no seu layout.
    pub fn recalculate_layout(&mut self, parent_id: NodeId) {
        let (children, parent_rect, layout) = match self.get_node(parent_id) {
            Some(node) => {
                // Se for scratchpad, não recalculamos layout dos filhos (eles são flutuantes)
                if matches!(node.node_type, NodeType::Scratchpad) {
                    return;
                }
                (node.children.clone(), node.geometry, node.get_layout())
            },
            None => return,
        };

        if children.is_empty() {
            return;
        }

        // Filtra apenas janelas não flutuantes para o layout tiling
        let tiling_children: Vec<NodeId> = children.iter().filter(|&&id| {
            if let Some(node) = self.get_node(id) {
                !matches!(node.node_type, NodeType::Window { is_floating: true, .. })
            } else {
                false
            }
        }).copied().collect();

        if tiling_children.is_empty() { return; }

        let num_children = tiling_children.len() as u16;

        match layout {
            Layout::SplitH => {
                let child_width = parent_rect.width / num_children;
                for (i, &child_id) in tiling_children.iter().enumerate() {
                    if let Some(Some(child_node)) = self.nodes.get_mut(child_id) {
                        child_node.geometry = Rect {
                            x: parent_rect.x + (i as i16 * child_width as i16),
                            y: parent_rect.y,
                            width: if i == tiling_children.len() - 1 {
                                parent_rect.width - (i as u16 * child_width)
                            } else {
                                child_width
                            },
                            height: parent_rect.height,
                        };
                        let cid = child_node.id;
                        self.recalculate_layout(cid);
                    }
                }
            }
            Layout::SplitV => {
                let child_height = parent_rect.height / num_children;
                for (i, &child_id) in tiling_children.iter().enumerate() {
                    if let Some(Some(child_node)) = self.nodes.get_mut(child_id) {
                        child_node.geometry = Rect {
                            x: parent_rect.x,
                            y: parent_rect.y + (i as i16 * child_height as i16),
                            width: parent_rect.width,
                            height: if i == tiling_children.len() - 1 {
                                parent_rect.height - (i as u16 * child_height)
                            } else {
                                child_height
                            },
                        };
                        let cid = child_node.id;
                        self.recalculate_layout(cid);
                    }
                }
            }
            _ => {}
        }
    }

    /// Remove um nó e todos os seus filhos recursivamente.
    pub fn remove_node(&mut self, id: NodeId) {
        if self.focused_node_id == Some(id) {
            self.focused_node_id = None;
        }

        let (parent_id, children, n_type) = if let Some(Some(node)) = self.nodes.get(id) {
            (node.parent, node.children.clone(), node.node_type.clone())
        } else {
            return;
        };

        for child_id in children {
            self.remove_node(child_id);
        }

        if let Some(p_id) = parent_id {
            if let Some(Some(parent_node)) = self.nodes.get_mut(p_id) {
                parent_node.children.retain(|&c| c != id);
            }
            self.recalculate_layout(p_id);
        }
        
        if let NodeType::Window { window_id, .. } = n_type {
            self.window_map.remove(&window_id);
        }

        self.nodes[id] = None;
    }

    pub fn get_node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id)?.as_ref()
    }

    pub fn set_geometry(&mut self, id: NodeId, rect: Rect) {
        if let Some(Some(node)) = self.nodes.get_mut(id) {
            node.geometry = rect;
        }
    }
    
    pub fn get_node_by_window_id(&self, window_id: WindowId) -> Option<NodeId> {
        self.window_map.get(&window_id).copied()
    }

    pub fn set_focus(&mut self, id: NodeId) {
        if self.nodes.get(id).and_then(|n| n.as_ref()).is_some() {
            self.focused_node_id = Some(id);
        }
    }

    pub fn get_focused_window_id(&self) -> Option<WindowId> {
        self.focused_node_id.and_then(|id| self.get_node(id)).and_then(|node| {
            if let NodeType::Window { window_id, .. } = node.node_type {
                Some(window_id)
            } else {
                None
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tree_creation() {
        let tree = Tree::new();
        let root = tree.get_node(tree.root_id).unwrap();
        assert!(matches!(root.node_type, NodeType::Root));
    }

    #[test]
    fn test_add_and_remove_window() {
        let mut tree = Tree::new();
        let ws_id = tree.add_child(tree.root_id, NodeType::Workspace { name: "1".into(), layout: Layout::SplitH }).unwrap();
        let win_id = tree.add_child(ws_id, NodeType::Window { window_id: 100, is_floating: false }).unwrap();
        assert_eq!(tree.get_node_by_window_id(100), Some(win_id));
        tree.remove_node(win_id);
        assert!(tree.get_node(win_id).is_none());
    }
}
