# GPUI (`gpui-ce` 0.3.0) & `gpui-component` (0.13.0) Reference

This file captures the verified API surface from the rustdoc JSONs for `gpui-ce` `0.3.0` and `gpui-component` `0.13.0` so future sessions do not need to re-read the large JSON files.

---

## 1. Crate Setup (`Cargo.toml`)

- **Core UI crate:** `gpui-pre` (`=0.3.16`) — library crate name is `gpui` (`gpui = { package = "gpui-pre", version = "=0.3.16" }`, aligned with `gpui-component` 0.13.0).
- **Component library:** `gpui-component` (`0.13.0`) — library crate name is `gpui_component`.
- **Note:** `gpui-component` 0.13.0 already pulls in `rust-i18n`, `sys-locale`, `rust-embed`, `ropey`, `ashpd`, `accesskit`, `taffy`, `resvg`, `tiny-skia` in its dependency tree.

---

## 2. `gpui-ce` (`0.3.0`) Core Primitives

- **App & Lifecycle:** `App`, `AsyncApp`, `AppContext`, `BorrowAppContext`, `VisualContext`, `Window`, `WindowOptions`, `AssetSource`, `SharedString`, `SharedUri`.
- **Reactive State:** `Entity<T>`, `WeakEntity<T>`, `Context<T>`, `EventEmitter<E>`, `Subscription`, `Global`.
  - Pattern: `cx.new(|cx| ...)`, `cx.notify()`, `cx.observe(&entity, |this, entity, cx| ...)`, `cx.subscribe(&entity, |this, entity, event, cx| ...)`.
- **Rendering & Elements:** `Render`, `IntoElement`, `ParentElement`, `Styled`, `InteractiveElement`, `StatefulInteractiveElement`, `div`, `svg`, `img`, `canvas`, `list`, `uniform_list`, `anchored`, `deferred`, `text`.
- **Input, Actions & Keymap:** `actions!`, `register_action`, `keymap`, `ElementInputHandler`, `EntityInputHandler`, `FocusHandle`, `Focusable`.
- **Async & Animation:** `executor` (`ForegroundExecutor`, `BackgroundExecutor`, `cx.spawn(...)`, `cx.background_executor().spawn(...)`, `timer(...)`), `style_transitions`, `spring`, `animated`.

---

## 3. `gpui-component` (`0.13.0`) Modules & Key Exports

### App Shell, Window & Theme
- **Init & Locale:** `gpui_component::init(cx)`, `gpui_component::locale()`, `gpui_component::set_locale(...)`
- **Window & Root:** `Root`, `WindowExt`, `TitleBar` (`title_bar`), `WindowBorder`, `GlobalState`
- **Theme (`theme`):** `Theme`, `ActiveTheme`, `ThemeMode`, `ColorTokens`, `SemanticThemeTokens`, `SpacingTokens`, `RadiusTokens`, `ShadowTokens`, `TypographyTokens`

### Layout, Navigation & Containers
- **Sidebar (`sidebar`):** `Sidebar`, `SidebarCollapsible`, `SidebarItem`, `SidebarToggleButton`, `group`, `header`, `footer`, `menu`
- **Tabs (`tab`):** `tab`, `tab_bar`
- **Resizable & Dock (`resizable`, `dock`):** `ResizablePanelGroup`, `ResizablePanel`, `h_resizable`, `v_resizable`
- **Settings & Property Rows:**
  - `setting`: `settings`, `page`, `group`, `item`, `fields` (replaces `AdwPreferencesGroup`)
  - `description_list`: `DescriptionList`, `DescriptionItem`, `DescriptionText` (replaces `PropertyRow` / `ValueRow`)
- **Group / Accordion / Collapsible:** `group_box`, `accordion`, `collapsible`, `grid_layout`, `separator`, `empty`

### Overlays, Dialogs & Notifications
- **Dialog (`dialog`):** `dialog`, `alert_dialog`, `DialogHeader`, `DialogTitle`, `DialogDescription`, `DialogContent`, `footer`
- **Sheet (`sheet`):** `Sheet`, `SheetSettings`
- **Notification / Toast (`notification`):** `Notification`, `NotificationList`, `NotificationType`, `NotificationDelivery` (replaces `AdwToastOverlay`)
- **Menus & Popovers (`menu`, `popover`, `tooltip`):** `PopupMenu`, `PopupMenuItem`, `ContextMenu`, `ContextMenuExt`, `DropdownMenu`, `AppMenuBar`, `Popover`, `PopoverState`, `Tooltip`

### Forms, Controls & Indicators
- **Buttons (`button`):** `button`, `button_group`, `dropdown_button`, `toggle`
- **Inputs (`input`):** `InputState`, `Input`, `Rope`, `RopeExt`, `RopeLines` (supports single-line, multi-line, and code-editor + syntax highlighting via `highlighter`!)
- **Selection (`select`, `combobox`, `switch`, `checkbox`, `radio`, `slider`):**
  - `Select`, `SelectState`, `SelectDelegate`, `SelectItem`, `SearchableVec`
  - `Combobox`, `ComboboxState`, `ComboboxEvent`
  - `Switch`, `Checkbox`, `radio`, `slider`
- **Status & Progress (`badge`, `tag`, `spinner`, `progress`, `skeleton`):**
  - `Badge`, `Tag`, `TagVariant`, `Spinner`, `Progress`, `ProgressCircle` (replaces `CircularProgressBar`), `skeleton`

### Lists, Tables & Charts
- **Lists (`virtual_list`, `list`, `searchable_list`):** `VirtualList`, `v_virtual_list`, `h_virtual_list`, `VirtualListScrollHandle`
- **Tables (`table`):** `table`, `data_table`, `column`, `delegate`, `state` (ideal for `TopPage` process list)
- **Charts (`chart`, `plot`):** `LineChart`, `AreaChart`, `BarChart`, `PieChart`, `IntoPlot` (ideal for `ContainerResources`)
- **Icons (`icon`):** `icon_named!`, SVG icon rendering
