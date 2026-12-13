use gpui::prelude::*;
use gpui::{
    App, Bounds, Context, DragMoveEvent, IntoElement, Hsla, MouseButton, Pixels, Point,
    Render, SharedString, Window, WindowBounds, WindowOptions, div, px, relative, rgb, size,
};
use gpui_platform::application;

mod model;
mod theme;

use model::{DockNode, DockZone, Orientation, PanelId, Workspace};
use theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Projects,
    Editor,
}

struct Root {
    page: Page,
    ws: Workspace,
    project_name: SharedString,
}

#[derive(Clone)]
struct TabDrag {
    panel: PanelId,
}

#[derive(Clone)]
struct ResizeDrag {
    split_id: u32,
    start_ratio: f32,
    start: Point<Pixels>,
}

struct Ghost {
    label: SharedString,
    resizing: bool,
}

impl Render for Ghost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .when(self.resizing, |d| d.size(px(1.0)))
            .when(!self.resizing, |d| {
                d.bg(rgb(ACID))
                    .text_color(white())
                    .text_size(px(11.0))
                    .rounded(px(4.0))
                    .shadow_md()
                    .child(self.label.clone())
            })
    }
}

fn font() -> SharedString {
    "Liberation Sans".into()
}

fn ui_text(size: f32, color: impl Into<Hsla>) -> gpui::Div {
    div().text_size(px(size)).text_color(color)
}

fn label(text: impl Into<SharedString>) -> gpui::Div {
    ui_text(10.0, faint())
        .font_weight(gpui::FontWeight::BOLD)
        .child(text.into())
}

fn icon_button(glyph: &'static str, active: bool) -> gpui::Div {
    div()
        .size(px(30.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .when(active, |d| d.bg(rgb(ACID)).text_color(white()))
        .when(!active, |d| d.text_color(rgb(MUTED)).hover(|d| d.bg(rgb(PANEL_RAISED))))
        .text_size(px(14.0))
        .child(glyph)
}

fn avatar(initials: &str, tone: u32) -> gpui::Div {
    div()
        .size(px(26.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgb(tone))
        .border_2()
        .border_color(rgb(PANEL))
        .text_size(px(9.5))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(white())
        .child(initials.to_string())
}

impl Root {
    fn new() -> Self {
        Self {
            page: Page::Projects,
            ws: Workspace::default(),
            project_name: "Late night cut".into(),
        }
    }

    fn topbar(&self, center: gpui::Div, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .h(px(62.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_between()
            .px(px(18.0))
            .border_b_1()
            .border_color(rgb(BORDER))
            .bg(rgb(TOPBAR))
            .child(
                div()
                    .id("brand")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.page = Page::Projects;
                        cx.notify();
                    }))
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(23.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(INK))
                            .child("yave"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_w(px(0.0))
                    .child(center),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(avatar("JL", 0x3f8f85))
                    .child(
                        div()
                            .px(px(9.0))
                            .py(px(4.0))
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(rgb(BORDER))
                            .text_size(px(10.5))
                            .child("Share"),
                    )
                    .child(
                        div()
                            .px(px(11.0))
                            .py(px(4.0))
                            .rounded_full()
                            .bg(rgb(ACID))
                            .border_1()
                            .border_color(rgb(0x31254e))
                            .text_color(white())
                            .text_size(px(10.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child("Export"),
                    )
                    .child(icon_button("⚙", true)),
            )
    }

    fn projects_page(&self, cx: &mut Context<Self>) -> gpui::Div {
        let topbar = self.topbar(
            div()
                .text_size(px(11.0))
                .text_color(rgb(MUTED))
                .child("Your studio"),
            cx,
        );

        let cards = [
            ("Late night cut", "Edited 12 min ago", "MA", 0x7a6bb0, "00:01:42"),
            ("Studio session", "Edited yesterday", "JL", 0x3f8f85, "00:04:08"),
            ("Product launch", "Edited 3 days ago", "R", 0xc26a8a, "00:00:36"),
            ("Talk show — ep. 12", "Edited last week", "MA", 0x7a6bb0, "00:22:10"),
            ("Wedding highlights", "Edited Nov 28", "SK", 0x4f7fc0, "00:05:55"),
            ("Brand teaser", "Edited Nov 21", "JL", 0x3f8f85, "00:00:58"),
            ("Podcast clip 04", "Edited Nov 14", "MA", 0x7a6bb0, "00:09:31"),
            ("B-roll selects", "Edited Nov 03", "R", 0xc26a8a, "00:03:12"),
        ];

        let grid = div()
            .flex()
            .flex_wrap()
            .gap(px(16.0))
            .children(cards.iter().map(|(name, meta, who, tone, dur)| {
                let name = *name;
                div()
                    .id(SharedString::from(format!("card-{name}")))
                    .w(px(268.0))
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .rounded(px(10.0))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(PANEL))
                    .cursor_pointer()
                    .hover(|d| d.border_color(rgb(ACID)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.project_name = name.into();
                        this.page = Page::Editor;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .w_full()
                            .h(px(150.0))
                            .bg(rgb(0xffffff))
                            .border_b_1()
                            .border_color(rgb(0xf0ebf3))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(px(30.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(rgb(0xd9d4e0))
                                            .child("yave"),
                                    )
                                    .child(
                                        div()
                                            .px_2()
                                            .py(px(2.0))
                                            .rounded(px(3.0))
                                            .bg(rgb(0xf3eff7))
                                            .text_size(px(9.0))
                                            .text_color(rgb(FAINT))
                                            .child(*dur),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .px(px(12.0))
                            .py(px(10.0))
                            .flex()
                            .flex_col()
                            .gap(px(7.0))
                            .child(
                                div()
                                    .flex()
                                    .items_baseline()
                                    .gap_2()
                                    .child(
                                        ui_text(13.0, rgb(INK))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .child(name),
                                    )
                                    .child(
                                        ui_text(9.0, rgb(ACID))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .child("OWNED"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .child(ui_text(10.0, rgb(FAINT)).child(*meta))
                                    .child(div().flex_1())
                                    .child(avatar(who, *tone).size(px(22.0))),
                            ),
                    )
            }));

        let empty_hint = div()
            .mt(px(18.0))
            .p(px(22.0))
            .rounded(px(10.0))
            .border_1()
            .border_dashed()
            .border_color(rgb(BORDER))
            .flex()
            .items_center()
            .justify_center()
            .child(
                ui_text(12.0, rgb(MUTED))
                    .child("Create a project when you’re ready to start editing."),
            );

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(CANVAS))
            .text_color(rgb(INK))
            .child(topbar)
            .child(
                div().flex_1().overflow_hidden().flex().justify_center().child(
                    div()
                        .w_full()
                        .max_w(px(1180.0))
                        .px(px(20.0))
                        .pt(px(26.0))
                        .pb(px(36.0))
                        .flex()
                        .flex_col()
                        .gap(px(16.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_end()
                                .child(
                                    div()
                                        .id("new-project")
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .px(px(14.0))
                                        .py(px(8.0))
                                        .rounded(px(10.0))
                                        .bg(rgb(ACID))
                                        .text_color(white())
                                        .text_size(px(13.0))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .hover(|d| d.bg(rgb(0x5d5a93)))
                                        .child("+")
                                        .child("New project"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .px(px(10.0))
                                        .h(px(32.0))
                                        .w(px(300.0))
                                        .rounded(px(4.0))
                                        .border_1()
                                        .border_color(rgb(BORDER))
                                        .bg(rgb(PANEL))
                                        .child(ui_text(13.0, rgb(FAINT)).child("⌕"))
                                        .child(ui_text(12.0, rgb(FAINT)).child("Search projects")),
                                )
                                .child(div().flex_1())
                                .child(label("8 PROJECTS")),
                        )
                        .child(grid)
                        .child(empty_hint),
                ),
            )
    }

    fn editor_page(&self, cx: &mut Context<Self>) -> gpui::Div {
        let center = div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(self.project_name.clone()),
                    )
                    .child(ui_text(9.5, rgb(FAINT)).child("Saved · 1920×1080 · 30 fps")),
            );

        let topbar = self.topbar(center, cx);
        let panes = self
            .ws
            .root
            .as_ref()
            .map(|node| self.dock_node(node, cx))
            .unwrap_or_else(|| div().child("empty workspace").into_any_element());

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(CANVAS))
            .text_color(rgb(INK))
            .child(topbar)
            .child(div().flex_1().min_h(px(0.0)).w_full().child(panes))
    }

    fn dock_node(&self, node: &DockNode, cx: &mut Context<Self>) -> gpui::AnyElement {
        match node {
            DockNode::Stack { id, tabs, active } => {
                let id = *id;
                let active = *active;
                let visible: Vec<PanelId> = tabs
                    .iter()
                    .copied()
                    .filter(|p| self.ws.panel_visible(*p) || *p == active)
                    .collect();
                if visible.is_empty() {
                    return div().size_full().bg(rgb(PANEL)).into_any_element();
                }
                let strip = div()
                    .h(px(30.0))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .px(px(4.0))
                    .gap(px(2.0))
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(SHELL))
                    .children(visible.iter().map(|panel| {
                        let is_active = *panel == active;
                        let panel = *panel;
                        div()
                            .id(SharedString::from(format!("tab-{id}-{panel:?}")))
                            .h(px(24.0))
                            .px(px(9.0))
                            .flex()
                            .items_center()
                            .rounded_t(px(4.0))
                            .when(is_active, |d| {
                                d.bg(rgb(PANEL))
                                    .text_color(rgb(INK))
                                    .border_2()
                                    .border_color(rgb(0xa5a3d7))
                            })
                            .when(!is_active, |d| d.text_color(rgb(MUTED)).hover(|d| d.bg(rgb(0xf5eef8))))
                            .text_size(px(10.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    this.ws.activate(id, panel);
                                    cx.notify();
                                }),
                            )
                            .on_drag(TabDrag { panel }, move |drag, _, _, cx| {
                                let label = drag.panel.label();
                                cx.new(|_| Ghost {
                                    label: label.into(),
                                    resizing: false,
                                })
                            })
                            .child(panel.label())
                    }));

                let body = self.panel_body(active, cx);
                let mut stack = div()
                    .relative()
                    .size_full()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .bg(rgb(PANEL))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .child(strip)
                    .child(div().flex_1().min_h(px(0.0)).overflow_hidden().child(body));

                if cx.has_active_drag() {
                    stack = stack.child(self.drop_overlay(id, cx));
                }
                stack.into_any_element()
            }
            DockNode::Split {
                id,
                orientation,
                ratio,
                first,
                second,
            } => {
                let split_id = *id;
                let orientation = *orientation;
                let ratio = *ratio;
                let first = self.dock_node(first, cx);
                let second = self.dock_node(second, cx);
                let handle = div()
                    .id(SharedString::from(format!("resize-{split_id}")))
                    .flex_shrink_0()
                    .when(orientation == Orientation::Horizontal, |d| {
                        d.w(px(4.0)).h_full()
                    })
                    .when(orientation == Orientation::Vertical, |d| d.h(px(4.0)).w_full())
                    .cursor_col_resize()
                    .bg(rgb(CANVAS))
                    .hover(|d| d.bg(rgb(ACID)))
                    .on_drag(
                        ResizeDrag {
                            split_id,
                            start_ratio: ratio,
                            start: Point::default(),
                        },
                        |_, _, _, cx| {
                            cx.new(|_| Ghost {
                                label: "".into(),
                                resizing: true,
                            })
                        },
                    );

                let node = div()
                    .size_full()
                    .flex()
                    .when(orientation == Orientation::Horizontal, |d| d.flex_row())
                    .when(orientation == Orientation::Vertical, |d| d.flex_col())
                    .on_drag_move::<ResizeDrag>(cx.listener(
                        move |this: &mut Root, event: &DragMoveEvent<ResizeDrag>, _, cx| {
                            let drag = event.drag(cx);
                            let ratio = if orientation == Orientation::Horizontal {
                                (event.event.position.x - event.bounds.origin.x)
                                    / event.bounds.size.width
                            } else {
                                (event.event.position.y - event.bounds.origin.y)
                                    / event.bounds.size.height
                            };
                            this.ws.set_ratio(drag.split_id, ratio);
                            cx.notify();
                        },
                    ))
                    .child(
                        div()
                            .flex_shrink_0()
                            .when(orientation == Orientation::Horizontal, |d| {
                                d.h_full().w(relative(ratio))
                            })
                            .when(orientation == Orientation::Vertical, |d| {
                                d.w_full().h(relative(ratio))
                            })
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .child(first),
                    )
                    .child(handle)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .child(second),
                    );
                node.into_any_element()
            }
        }
    }

    fn drop_overlay(&self, stack_id: u32, cx: &mut Context<Self>) -> gpui::Div {
        let zone = |zone: DockZone,
                    top: Option<f32>,
                    left: Option<f32>,
                    w: Option<f32>,
                    h: Option<f32>|
         -> gpui::Stateful<gpui::Div> {
            let mut d = div()
                .absolute()
                .bg(rgb(ACID).opacity(0.10))
                .border_1()
                .border_color(rgb(ACID).opacity(0.5));
            if let Some(t) = top {
                d = d.top(relative(t));
            }
            if let Some(l) = left {
                d = d.left(relative(l));
            }
            if let Some(w) = w {
                d = d.w(relative(w));
            }
            if let Some(h) = h {
                d = d.h(relative(h));
            }
            d.id(SharedString::from(format!("drop-{stack_id}-{zone:?}")))
                .on_drop(cx.listener(move |this, drag: &TabDrag, _, cx| {
                    this.ws.dock(drag.panel, stack_id, zone);
                    cx.notify();
                }))
        };

        div()
            .absolute()
            .inset_0()
            .child(zone(DockZone::Left, Some(0.0), Some(0.0), Some(0.25), Some(1.0)))
            .child(zone(
                DockZone::Right,
                Some(0.0),
                Some(0.75),
                Some(0.25),
                Some(1.0),
            ))
            .child(zone(DockZone::Top, Some(0.0), Some(0.0), Some(1.0), Some(0.25)))
            .child(zone(
                DockZone::Bottom,
                Some(0.75),
                Some(0.0),
                Some(1.0),
                Some(0.25),
            ))
            .child(zone(
                DockZone::Center,
                Some(0.25),
                Some(0.25),
                Some(0.5),
                Some(0.5),
            ))
    }

    fn panel_body(&self, panel: PanelId, cx: &mut Context<Self>) -> gpui::AnyElement {
        match panel {
            PanelId::Media => self.media_panel(cx),
            PanelId::Preview => self.preview_panel(),
            PanelId::Source => self.source_panel(),
            PanelId::Inspector => self.inspector_panel(),
            PanelId::Timeline => self.timeline_panel(),
            PanelId::Assistant => self.assistant_panel(),
            PanelId::Comments => self.comments_panel(),
        }
    }

    fn media_panel(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let items = [
            ("interview_a.mp4", "00:42", VIDEO),
            ("skyline.mp4", "01:18", VIDEO),
            ("vo_take3.wav", "00:27", AUDIO),
            ("logo.png", "still", IMAGE),
            ("b-roll_city.mp4", "00:56", VIDEO),
            ("title.txt", "text", TEXT),
        ];
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .p(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex()
                            .gap(px(2.0))
                            .p(px(3.0))
                            .rounded(px(8.0))
                            .bg(rgb(PANEL_RAISED))
                            .child(
                                div()
                                    .px(px(9.0))
                                    .py(px(3.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(ACID))
                                    .text_color(white())
                                    .text_size(px(10.0))
                                    .child("Files"),
                            )
                            .child(ui_text(10.0, rgb(MUTED)).px(px(8.0)).py(px(3.0)).child("Moments"))
                            .child(ui_text(10.0, rgb(MUTED)).px(px(8.0)).py(px(3.0)).child("Transcript")),
                    )
                    .child(div().flex_1())
                    .child(label("+")),
            )
            .child(
                div()
                    .mx(px(10.0))
                    .mb(px(8.0))
                    .px(px(8.0))
                    .h(px(30.0))
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(8.0))
                    .bg(rgb(0xf7f3fa))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .child(ui_text(12.0, rgb(FAINT)).child("⌕"))
                    .child(ui_text(10.5, rgb(FAINT)).child("Search media")),
            )
            .child(
                div()
                    .mx(px(10.0))
                    .p(px(12.0))
                    .rounded(px(4.0))
                    .border_1()
                    .border_dashed()
                    .border_color(rgb(BORDER))
                    .text_center()
                    .child(ui_text(10.0, rgb(FAINT)).child("Drop media here")),
            )
            .child(
                div()
                    .p(px(10.0))
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .children(items.iter().map(|(name, dur, tone)| {
                        div()
                            .w(px(104.0))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .h(px(58.0))
                                    .w_full()
                                    .rounded(px(4.0))
                                    .bg(rgb(*tone).opacity(0.28))
                                    .border_1()
                                    .border_color(rgb(*tone).opacity(0.5))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        ui_text(9.0, rgb(INK).opacity(0.7))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .child(*dur),
                                    ),
                            )
                            .child(
                                ui_text(9.5, rgb(MUTED))
                                    .child(*name)
                                    .whitespace_nowrap(),
                            )
                    })),
            )
            .child(div().flex_1())
            .child(
                div()
                    .p(px(8.0))
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(label("PANELS"))
                    .child(div().flex_1())
                    .children(PanelId::ALL.iter().map(|p| {
                        let panel = *p;
                        div()
                            .id(SharedString::from(format!("toggle-{panel:?}")))
                            .px(px(6.0))
                            .py(px(2.0))
                            .rounded(px(3.0))
                            .when(self.ws.panel_visible(panel), |d| {
                                d.bg(rgb(ACID_SOFT)).text_color(rgb(ACID))
                            })
                            .when(!self.ws.panel_visible(panel), |d| d.text_color(rgb(FAINT)))
                            .text_size(px(9.0))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.ws.toggle_visible(panel);
                                cx.notify();
                            }))
                            .child(panel.label())
                    })),
            )
            .into_any_element()
    }

    fn preview_panel(&self) -> gpui::AnyElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xf3f0f5))
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(px(22.0))
                    .child(
                        div()
                            .w_full()
                            .max_w(px(720.0))
                            .aspect_ratio(16.0/9.0)
                            .rounded(px(3.0))
                            .bg(rgb(0x141216))
                            .border_1()
                            .border_color(rgb(0x2c2831))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap_2()
                            .child(
                                div()
                                    .size(px(46.0))
                                    .rounded_full()
                                    .border_2()
                                    .border_color(rgb(0xffffff).opacity(0.55))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        ui_text(15.0, white().opacity(0.85))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .child("▶"),
                                    ),
                            )
                            .child(
                                ui_text(10.5, white().opacity(0.55)).child("Program monitor · 1920×1080"),
                            ),
                    ),
            )
            .child(
                div()
                    .h(px(38.0))
                    .flex_shrink_0()
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(PANEL))
                    .child(
                        ui_text(10.5, rgb(INK))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child("00:00:42:11"),
                    )
                    .child(div().flex_1())
                    .child(ui_text(11.0, rgb(MUTED)).child("⏮  ◀  ▶  ▶  ⏭"))
                    .child(div().flex_1())
                    .child(ui_text(10.0, rgb(FAINT)).child("Fit  ·  100%")),
            )
            .into_any_element()
    }

    fn source_panel(&self) -> gpui::AnyElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x1b181e))
            .items_center()
            .justify_center()
            .gap_2()
            .child(
                div()
                    .w(px(480.0))
                    .max_w(relative(0.8))
                    .aspect_ratio(16.0/9.0)
                    .bg(rgb(0x0e0d10))
                    .border_1()
                    .border_color(rgb(0x332e39)),
            )
            .child(ui_text(10.0, white().opacity(0.5)).child("Source monitor · no clip loaded"))
            .into_any_element()
    }

    fn inspector_panel(&self) -> gpui::AnyElement {
        let row = |name: &'static str, value: &'static str| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(10.0))
                .py(px(7.0))
                .border_b_1()
                .border_color(rgb(0xf0ecf4))
                .child(ui_text(10.5, rgb(MUTED)).child(name))
                .child(
                    div()
                        .px_2()
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(rgb(0xf6f2f9))
                        .border_1()
                        .border_color(rgb(BORDER))
                        .text_size(px(10.0))
                        .child(value),
                )
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .p(px(10.0))
                    .text_size(px(11.5))
                    .font_weight(gpui::FontWeight::BOLD)
                    .child("Clip inspector"),
            )
            .child(row("Position", "0.0, 0.0"))
            .child(row("Scale", "100%"))
            .child(row("Rotation", "0°"))
            .child(row("Opacity", "100%"))
            .child(row("Blend mode", "Normal"))
            .child(
                div()
                    .p(px(10.0))
                    .flex()
                    .flex_col()
                    .gap(px(7.0))
                    .child(label("AUDIO"))
                    .child(
                        div()
                            .h(px(5.0))
                            .w_full()
                            .rounded(px(3.0))
                            .bg(rgb(BORDER))
                            .child(div().h_full().w(relative(0.78)).rounded(px(3.0)).bg(rgb(AUDIO))),
                    )
                    .child(ui_text(9.5, rgb(FAINT)).child("-6.0 dB")),
            )
            .into_any_element()
    }

    fn timeline_panel(&self) -> gpui::AnyElement {
        let tracks = [
            ("V2", VIDEO, vec![(0.06, 0.16, "title"), (0.55, 0.2, "logo")]),
            (
                "V1",
                VIDEO,
                vec![(0.02, 0.3, "interview_a"), (0.34, 0.22, "skyline"), (0.58, 0.34, "b-roll")],
            ),
            ("A1", AUDIO, vec![(0.03, 0.52, "dialogue"), (0.57, 0.3, "music")]),
            ("A2", AUDIO, vec![(0.22, 0.42, "room tone")]),
        ];

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(34.0))
                    .flex_shrink_0()
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(PANEL))
                    .child(
                        ui_text(10.0, rgb(INK))
                            .font_weight(gpui::FontWeight::BOLD)
                            .child("00:00:42:11"),
                    )
                    .child(ui_text(10.0, rgb(MUTED)).child("⏮  ◀  ▶  ⏭"))
                    .child(div().flex_1())
                    .child(ui_text(9.5, rgb(FAINT)).child("Snap  ·  30 fps  ·  00:01:42")),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .flex()
                    .child(
                        div()
                            .w(px(118.0))
                            .flex_shrink_0()
                            .border_r_1()
                            .border_color(rgb(BORDER))
                            .bg(rgb(0xfaf7fc))
                            .child(
                                div()
                                    .h(px(24.0))
                                    .border_b_1()
                                    .border_color(rgb(BORDER))
                                    .flex()
                                    .items_center()
                                    .px(px(8.0))
                                    .child(label("TRACKS")),
                            )
                            .children(tracks.iter().map(|(name, tone, _)| {
                                div()
                                    .h(px(38.0))
                                    .border_b_1()
                                    .border_color(rgb(0xf0ecf4))
                                    .px(px(8.0))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .w(px(3.0))
                                            .h(px(20.0))
                                            .rounded(px(2.0))
                                            .bg(rgb(*tone)),
                                    )
                                    .child(
                                        ui_text(10.5, rgb(INK))
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .child(*name),
                                    )
                                    .child(div().flex_1())
                                    .child(ui_text(10.0, rgb(FAINT)).child("◉"))
                            })),
                    )
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w(px(0.0))
                            .bg(rgb(0xfdfbfe))
                            .child(
                                div()
                                    .h(px(24.0))
                                    .border_b_1()
                                    .border_color(rgb(BORDER))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .px(px(6.0))
                                    .children((0..9).map(|i| {
                                        ui_text(8.0, rgb(FAINT))
                                            .child(format!("00:{:02}", i * 10))
                                    })),
                            )
                            .children(tracks.iter().enumerate().map(|(i, (_, tone, clips))| {
                                div()
                                    .relative()
                                    .h(px(38.0))
                                    .border_b_1()
                                    .border_color(rgb(0xf0ecf4))
                                    .children(clips.iter().map(|(left, width, name)| {
                                        div()
                                            .absolute()
                                            .top(px(4.0))
                                            .left(relative(*left))
                                            .w(relative(*width))
                                            .h(px(30.0))
                                            .rounded(px(3.0))
                                            .bg(rgb(*tone).opacity(0.38))
                                            .border_1()
                                            .border_color(rgb(*tone))
                                            .px(px(6.0))
                                            .flex()
                                            .items_center()
                                            .child(
                                                ui_text(9.0, rgb(INK).opacity(0.8))
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .child(*name),
                                            )
                                    }))
                                    .when(i == 3, |d| d.child(
                                        div()
                                            .absolute()
                                            .left(relative(0.465))
                                            .top(px(0.0))
                                            .w(px(2.0))
                                            .h(px(38.0))
                                            .bg(rgb(PLAYHEAD))
                                    ))
                            })),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(relative(0.30))
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .w(px(2.0))
                            .bg(rgb(PLAYHEAD)),
                    ),
            )
            .into_any_element()
    }

    fn assistant_panel(&self) -> gpui::AnyElement {
        let bubble = |who: &'static str, text: &'static str, mine: bool| {
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .items_start()
                .when(mine, |d| d.items_end())
                .child(label(if mine { "YOU" } else { who }))
                .child(
                    div()
                        .px(px(9.0))
                        .py(px(7.0))
                        .rounded(px(6.0))
                        .max_w(relative(0.9))
                        .when(mine, |d| d.bg(rgb(ACID)).text_color(white()))
                        .when(!mine, |d| d.bg(rgb(0xf7f3fa)).border_1().border_color(rgb(BORDER)))
                        .text_size(px(11.0))
                        .child(text),
                )
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .p(px(10.0))
                    .border_b_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .size(px(7.0))
                            .rounded_full()
                            .bg(rgb(0x4caf7d)),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .child("Assistant"),
                    )
                    .child(div().flex_1())
                    .child(label("GPT-5 · ONLINE")),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .p(px(10.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(bubble("ASSISTANT", "I can tighten the intro and cut the dead air before the skyline shot.", false))
                    .child(bubble("YOU", "Do it, keep it under 90 seconds.", true))
                    .child(bubble("ASSISTANT", "Done. Trimmed 00:00:08:04 and added a 12-frame crossfade into the b-roll.", false)),
            )
            .child(
                div()
                    .p(px(8.0))
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .child(
                        div()
                            .px(px(10.0))
                            .py(px(8.0))
                            .rounded(px(4.0))
                            .border_1()
                            .border_color(rgb(BORDER))
                            .bg(rgb(0xfaf7fc))
                            .child(ui_text(11.0, rgb(FAINT)).child("Ask the assistant…")),
                    ),
            )
            .into_any_element()
    }

    fn comments_panel(&self) -> gpui::AnyElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .p(px(10.0))
            .gap(px(10.0))
            .child(label("2 OPEN COMMENTS"))
            .children([
                ("Jordan", "Can we hold on the skyline two more beats?", "00:00:18:02"),
                ("Sam", "Lower the music under the VO here.", "00:00:31:14"),
            ]
            .iter()
            .map(|(who, text, at)| {
                div()
                    .p(px(9.0))
                    .rounded(px(5.0))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .bg(rgb(0xfbf9fd))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                ui_text(10.0, rgb(INK))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .child(*who),
                            )
                            .child(div().flex_1())
                            .child(ui_text(9.0, rgb(ACID)).child(*at)),
                    )
                    .child(ui_text(10.5, rgb(MUTED)).child(*text))
            }))
            .into_any_element()
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = match self.page {
            Page::Projects => self.projects_page(cx),
            Page::Editor => self.editor_page(cx),
        };
        div()
            .size_full()
            .font_family(font())
            .bg(rgb(CANVAS))
            .text_color(rgb(INK))

            .child(page)
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1440.0), px(900.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Root::new()),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
