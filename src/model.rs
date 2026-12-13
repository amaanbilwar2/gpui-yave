//! Workspace dock tree. The shape mirrors Yave's stored layout so the default
//! editor arrangement is the real one: media/inspector above preview/source,
//! timeline below them, assistant/comments on the right.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelId {
    Media,
    Preview,
    Source,
    Inspector,
    Timeline,
    Assistant,
    Comments,
}

impl PanelId {
    pub const ALL: [PanelId; 7] = [
        PanelId::Media,
        PanelId::Preview,
        PanelId::Source,
        PanelId::Inspector,
        PanelId::Timeline,
        PanelId::Assistant,
        PanelId::Comments,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PanelId::Media => "Media",
            PanelId::Preview => "Preview",
            PanelId::Source => "Source",
            PanelId::Inspector => "Effects",
            PanelId::Timeline => "Timeline",
            PanelId::Assistant => "Yave AI",
            PanelId::Comments => "Comments",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockZone {
    Left,
    Right,
    Top,
    Bottom,
    Center,
}

#[derive(Clone, Debug)]
pub enum DockNode {
    Stack {
        id: u32,
        tabs: Vec<PanelId>,
        active: PanelId,
    },
    Split {
        id: u32,
        orientation: Orientation,
        ratio: f32,
        first: Box<DockNode>,
        second: Box<DockNode>,
    },
}

#[derive(Clone, Debug)]
pub struct Workspace {
    pub root: Option<DockNode>,
    pub visible: Vec<PanelId>,
    pub next_id: u32,
}

impl Default for Workspace {
    fn default() -> Self {
        let mut ws = Self {
            root: None,
            visible: vec![
                PanelId::Media,
                PanelId::Preview,
                PanelId::Inspector,
                PanelId::Timeline,
                PanelId::Assistant,
            ],
            next_id: 100,
        };
        ws.root = Some(DockNode::Split {
            id: 0,
            orientation: Orientation::Horizontal,
            ratio: 0.76474,
            first: Box::new(DockNode::Split {
                id: 1,
                orientation: Orientation::Vertical,
                ratio: 0.58107,
                first: Box::new(DockNode::Split {
                    id: 2,
                    orientation: Orientation::Horizontal,
                    ratio: 0.32029,
                    first: Box::new(DockNode::Stack {
                        id: 3,
                        tabs: vec![PanelId::Media, PanelId::Inspector],
                        active: PanelId::Media,
                    }),
                    second: Box::new(DockNode::Stack {
                        id: 4,
                        tabs: vec![PanelId::Preview, PanelId::Source],
                        active: PanelId::Preview,
                    }),
                }),
                second: Box::new(DockNode::Stack {
                    id: 5,
                    tabs: vec![PanelId::Timeline],
                    active: PanelId::Timeline,
                }),
            }),
            second: Box::new(DockNode::Stack {
                id: 6,
                tabs: vec![PanelId::Assistant, PanelId::Comments],
                active: PanelId::Assistant,
            }),
        });
        ws
    }
}

impl Workspace {
    pub fn activate(&mut self, stack_id: u32, panel: PanelId) {
        if let Some(node) = self.root.as_mut() {
            activate_in(node, stack_id, panel);
        }
    }

    pub fn toggle_visible(&mut self, panel: PanelId) {
        if self.visible.contains(&panel) {
            self.visible.retain(|p| *p != panel);
        } else {
            self.visible.push(panel);
        }
    }

    pub fn panel_visible(&self, panel: PanelId) -> bool {
        self.visible.contains(&panel)
    }

    pub fn dock(&mut self, panel: PanelId, target_stack: u32, zone: DockZone) {
        let Some(root) = self.root.take() else { return };
        let mut root = root;
        let removed = remove_panel(&mut root, panel);
        let mut root = match root_after_removal(root) {
            Some(node) => node,
            None => {
                // Never leave the workspace empty: rebuild a single stack.
                DockNode::Stack {
                    id: self.next_id,
                    tabs: vec![panel],
                    active: panel,
                }
            }
        };
        self.next_id += 1;
        match zone {
            DockZone::Center => {
                if !add_tab(&mut root, target_stack, panel) {
                    root = DockNode::Split {
                        id: self.next_id,
                        orientation: Orientation::Horizontal,
                        ratio: 0.5,
                        first: Box::new(root),
                        second: Box::new(DockNode::Stack {
                            id: self.next_id + 1,
                            tabs: vec![panel],
                            active: panel,
                        }),
                    };
                }
            }
            _ => {
                let new_stack = DockNode::Stack {
                    id: self.next_id + 1,
                    tabs: vec![panel],
                    active: panel,
                };
                let orientation = match zone {
                    DockZone::Left | DockZone::Right => Orientation::Horizontal,
                    _ => Orientation::Vertical,
                };
                let first_is_new = matches!(zone, DockZone::Left | DockZone::Top);
                if !split_at(&mut root, target_stack, orientation, new_stack, first_is_new) {
                    root = DockNode::Split {
                        id: self.next_id,
                        orientation,
                        ratio: 0.7,
                        first: Box::new(root),
                        second: Box::new(DockNode::Stack {
                            id: self.next_id + 1,
                            tabs: vec![panel],
                            active: panel,
                        }),
                    };
                }
            }
        }
        let _ = removed;
        self.root = Some(root);
        if !self.visible.contains(&panel) {
            self.visible.push(panel);
        }
    }

    pub fn set_ratio(&mut self, split_id: u32, ratio: f32) {
        if let Some(node) = self.root.as_mut() {
            set_ratio_in(node, split_id, ratio.clamp(0.12, 0.88));
        }
    }
}

fn activate_in(node: &mut DockNode, stack_id: u32, panel: PanelId) {
    match node {
        DockNode::Stack { id, active, .. } if *id == stack_id => *active = panel,
        DockNode::Stack { .. } => {}
        DockNode::Split { first, second, .. } => {
            activate_in(first, stack_id, panel);
            activate_in(second, stack_id, panel);
        }
    }
}

fn set_ratio_in(node: &mut DockNode, split_id: u32, ratio: f32) {
    match node {
        DockNode::Stack { .. } => {}
        DockNode::Split {
            id,
            ratio: current,
            first,
            second,
            ..
        } => {
            if *id == split_id {
                *current = ratio;
            } else {
                set_ratio_in(first, split_id, ratio);
                set_ratio_in(second, split_id, ratio);
            }
        }
    }
}

fn add_tab(node: &mut DockNode, stack_id: u32, panel: PanelId) -> bool {
    match node {
        DockNode::Stack { id, tabs, active } if *id == stack_id => {
            if !tabs.contains(&panel) {
                tabs.push(panel);
            }
            *active = panel;
            true
        }
        DockNode::Stack { .. } => false,
        DockNode::Split { first, second, .. } => {
            add_tab(first, stack_id, panel) || add_tab(second, stack_id, panel)
        }
    }
}

fn split_at(
    node: &mut DockNode,
    stack_id: u32,
    orientation: Orientation,
    new_stack: DockNode,
    new_first: bool,
) -> bool {
    match node {
        DockNode::Stack { id, .. } if *id == stack_id => {
            let old = std::mem::replace(
                node,
                DockNode::Stack {
                    id: 0,
                    tabs: vec![],
                    active: PanelId::Media,
                },
            );
            let split = DockNode::Split {
                id: stack_id.wrapping_mul(7919).wrapping_add(1),
                orientation,
                ratio: 0.5,
                first: Box::new(if new_first {
                    new_stack.clone()
                } else {
                    old.clone()
                }),
                second: Box::new(if new_first { old } else { new_stack }),
            };
            *node = split;
            true
        }
        DockNode::Stack { .. } => false,
        DockNode::Split { first, second, .. } => {
            split_at(first, stack_id, orientation, new_stack.clone(), new_first)
                || split_at(second, stack_id, orientation, new_stack, new_first)
        }
    }
}

fn remove_panel(node: &mut DockNode, panel: PanelId) -> bool {
    match node {
        DockNode::Stack { tabs, active, .. } => {
            tabs.retain(|p| *p != panel);
            if tabs.is_empty() {
                return true;
            }
            if *active == panel {
                *active = tabs[0];
            }
            false
        }
        DockNode::Split { first, second, .. } => {
            let mut empty_first = false;
            if !first.is_empty_stack() {
                empty_first = remove_panel(first, panel);
            }
            let mut empty_second = false;
            if !second.is_empty_stack() {
                empty_second = remove_panel(second, panel);
            }
            if empty_first && empty_second {
                false
            } else if empty_first {
                take_sibling(second)
            } else if empty_second {
                take_sibling(first)
            } else {
                false
            }
        }
    }
}

fn take_sibling(node: &mut DockNode) -> bool {
    let sibling = std::mem::replace(
        node,
        DockNode::Stack {
            id: 0,
            tabs: vec![],
            active: PanelId::Media,
        },
    );
    *node = sibling;
    false
}

fn root_after_removal(root: DockNode) -> Option<DockNode> {
    if root.is_empty_stack() { None } else { Some(root) }
}

impl DockNode {
    fn is_empty_stack(&self) -> bool {
        match self {
            DockNode::Stack { tabs, .. } => tabs.is_empty(),
            DockNode::Split { first, second, .. } => {
                first.is_empty_stack() && second.is_empty_stack()
            }
        }
    }
}
