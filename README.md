# gpui-yave

Yave's Projects and Editor UI, rebuilt as a native desktop app on
[GPUI](https://github.com/zed-industries/gpui) (the UI framework behind Zed).

This is a UI-only port. There is no persistence, media pipeline, or backend:
the project catalog, media bin, timeline, assistant chat, and comments are
sample data.

## Run

```sh
cargo run
```

On a machine without a desktop session, GPUI needs a Wayland or X11 display:

```sh
WAYLAND_DISPLAY=<socket> XDG_RUNTIME_DIR=/run/user/1000 cargo run
```

The GPUI source is vendored at `upstream-gpui/` and linked by path. It is a
shallow clone of `zed-industries/gpui` pinned at commit
`5a8fc7705245321f2b099136710c4085c74b39ba`.

## What is implemented

- **Projects page**: brand ribbon, project grid (16:9 cover, title, updated
  meta, collaborator avatars), search field, New project action, empty-state
  strip. Clicking a card opens the editor.
- **Editor page**: 62px ribbon with project name and Share/Export actions, and
  the real Yave default dock layout: 76.5/23.5 root split, media/effects stack
  over preview/source on the left top, timeline below, Yave AI/comments on the
  right.
- **Workspace docking**: every stack's tabs are draggable. While dragging, each
  stack shows five drop zones (left, right, top, bottom, center). Center docks
  the panel as a tab; edges split the stack in that direction. Splits are
  resizable by dragging the gutters, and the Media footer toggles panel
  visibility.
- **Panels**: media library with Files/Moments/Transcript tabs, program monitor
  with transport, source monitor, effects inspector, timeline with ruler,
  tracks, clips and playhead, Yave AI chat, comments.
