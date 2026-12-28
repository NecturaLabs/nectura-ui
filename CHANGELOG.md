# Changelog

All notable changes to nectura-ui are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html); before 1.0 a minor version may break
the API. Applications pin a commit through their submodule pointer; each release is a tag and a
[GitHub release](https://github.com/NecturaLabs/nectura-ui/releases).

## [Unreleased]

### Added

- `Palette::control_ring`, `kit::paint::control_rim`: a control's outline where the theme draws one.
- `Popover::above` and `Menu::submenu_with_value`, which shows the current choice beside the caret.
- `DocTab::counts_hidden`, `SplitHandle::line_inset` and `Surfaces::pane_header_band`.
- `ToolButton::icon_only`, `ToolButton::label_only`, `Badge::plain` and `SearchField::launcher`.
- `Popover::gap`, `UnderlineTabs::seam`, `LinkButton::quiet` and `LinkButton::mono`.
- `Roving::cancel_focus` and `surface::reveal_focus`.
- `Roving::interact`, `skip`, `has_focus` and `pending`: one Tab stop for rows an application paints
  itself, such as lines of code. `row::step_focused` moves in whichever list or pane has focus, for an
  application's own motion keys, and Home, End and the page keys go through every `Roving` list.
- `show_focus`: draws keyboard focus after an application's own key has moved it.
- `surface::scroll_stop`: a pane that only scrolls takes keyboard focus and scrolls with the keys.
- `Palette::disabled_icon`, `Palette::danger_ground`, `theme::fuller` and `Metrics::tool_group_gap`.
- `Crossfade`: fades the window from its old look to its new one, for a change of theme.
- `TreeRow::current`: the row that is the current one of its kind (the checked-out branch), in the
  main text colour and semibold, apart from the selection.
- `Palette::wash`: the base colour of a badge's, chip's or pill's fill.
- `Dialog::icon_tone`: the tone of a dialog's icon where it is not destructive, so a question
  asked because something may go wrong has an amber triangle rather than an accent one.
- `Tone::Information` (cyan), `Tone::Done` (violet) and `Tone::Quiet` (slate), with the `Palette`
  colours `information`, `done` and `quiet` in every theme and at high contrast. An application
  that matches every `Tone`, uses `Tone::ALL` as an array or writes a `Palette` has to add them.
- Documentation for every public item; `missing_docs` keeps it that way.
- `REUSE.toml` and `LICENSES/`: the copyright and licence of every file, checked by `reuse lint` in CI.
- `DialogWidth::Wide`: a dialog width for lists whose rows have several columns, set by
  `dialog_width_wide` and capped to the modal room.
- `TreeRow::glyph_chevron`: a row with children and no icon draws its chevron in the icon
  column and its label in the label column, so folders and leaves at one level line up.
- An empty state's primary action and secondary link can each be unavailable with their own
  tooltip and accessible explanation.

### Changed

- Midnight and Daylight have a blue accent of their own and neutral greys, and selection is
  neutral. `accent2` is the accent. Observatory keeps its palette.
- Light text on dark themes is drawn at its real weight, not egui's thicker default.
- The type scale has fewer steps: 15, 13, 12 and 11 points.
- `Badge`, `CountBadge` and ref pills are small tags. `Palette::pill` gives a trace of the lane, and a
  full ground only to the checked-out branch.
- **Breaking:** `avatar::colors` takes only the palette: initials are neutral.
- **Breaking:** `Segmented::strong_badges` is replaced by `Segmented::bare`: no track, plain counts, and
  an icon only where the name is hidden.
- A `Dialog`'s icon shows only when it warns or destroys.
- A selected `Card` has a ring without a wash.
- A `TreeRow` leaf without an icon keeps the icon's room.
- Buttons, select triggers, keycaps, segmented tracks and active tabs are told apart by their fill;
  only high contrast outlines them. Their contact shadows and highlights are gone in Standard.
- A `Segmented` option answers a press before it is chosen, and a disabled one still shows its value.
- A `Card` that is one button is told apart by its fill, without an outline.
- Tonal buttons and ref pills are tinted with the saturated fill of their colour, not its pale text
  colour, which left them grey.
- A button's shortcut reads at 4.5:1 instead of 40% of the label.
- A disabled icon-only button is a faint bare icon instead of a box around it.
- `ToolButton` is an icon beside its label in every density. `ToolLayout`, `ToolButton::layout`,
  `Metrics::tool_layout` and `Metrics::tool_min_width` are removed; `tool_divider` is a gap.
- The two top bars are one surface with no seam between them.
- Seams are softer in every theme (at least 1.22:1), and the raised greys are neutral instead of
  leaning blue.
- `Palette::tonal` and `Palette::pill` return their ring as an `Option`.
- Text fields have no outline at rest, only their fill; high contrast keeps it.
- A `Select` in a light theme has the text fields' fill, so a form's controls look alike.
- Section labels are in sentence case instead of capitals: `row::caps_galley` is now `label_galley`.
- A dialog's icon is neutral, without a disc, unless `Dialog::icon_tone` or `destructive` says more.
- `EmptyState::filtered` is its title and action, without a sentence between them.
- A context menu outlines the row it acts on while it is open.
- A dialog that follows another keeps the scrim up, and is never seen at another size than its own.
- A `Banner`'s seam is the ordinary border; its tone is in the icon (high contrast has both).
- A `Banner` and a `Callout` are neutral, with their tone in the icon; a danger callout is red. A wide wash of
  amber read as brown on dark themes and beige on light ones.
- High contrast keeps the wash colours of the theme; only what is written on them is lifted.
- A text field's counter stays `warning` however long the text is: it only advises.
- Tall `Skeleton` rows stand for a title and thinner lines instead of one thick bar.
- Badges, chips and pills take their fill from `Palette::wash`, so on a light theme they keep their
  colour instead of going beige or grey.
- Midnight's `warning` is a brighter amber, lane 9 is silver instead of sand, and the request
  fields' `time` is steel blue instead of olive in every theme. Daylight's `number` is a cleaner
  orange.
- **Breaking:** `kit::glass::destroy` takes a `kit::glass::ExitContext`, made with
  `ExitContext::from_on_exit(gl)` from the context eframe passes to `App::on_exit`. Deleting the
  blur's OpenGL objects is sound only while that context is current, which safe Rust cannot check;
  the token marks that call site; it does not prove the context is current. Change `destroy(gl)` to
  `destroy(ExitContext::from_on_exit(gl))`.
- `tree_indent` is 14 instead of 20, so nested tree rows sit closer to their parent.
- `TreeRow::icon_tone` colours a row's chevron when the row has children and no icon.
- A `TreeRow` whose label is cut shows the whole label on hover, above the row's own tooltip.
- A `Callout` spans the width it is given, however short its text; it used to end where its
  wrapped text ended, short of the fields around it.
- A `TextArea` shows its scroll bar only once its text is taller than its most rows.
- Buttons, fields, cards, menus, tabs and seams stand out from the surface under them in every
  theme and style.

### Removed

- `LabelStyle`, `Design::labels`, `Metrics::detail_pad`, `Metrics::tool_divider_margin`,
  `theme::FOCUS_EDGE`, `paint::focus_edge` and `paint::focus_edge_alpha`.
- `Palette::fields` and `Fields`: plain metadata takes the text colours.
- `Metrics::graph_ring`; `graph_head_halo` and its alpha are now `graph_head_ring` and
  `graph_head_gap`.

### Fixed

- A `Select` no longer lays out a label of any length whole. The closed control and each row of
  its open list lay out at most the first 4096 characters of a label and paint at most three rows,
  ending in an ellipsis; a megabyte value made the control hundreds of thousands of points tall and
  slow to lay out, and a megabyte option did the same to the list. A cut label says itself on hover:
  its first 600 characters and, when there are more, how many characters it has. A screen reader
  still gets the whole label. A cut value's tooltip replaces the one set with `Select::tooltip`.
- `Select::fit_to_options` is no wider than the room its host has.
- A popover, a menu and a select's list are no Tab stops themselves; each was one, without a name.
- Tab goes round an open menu instead of leaving it open behind the page, and closes a select's list
  and goes on to the next control. The option the arrows reach in a list is announced.
- A notification card that has keyboard focus has a focus ring.
- `overlay::scroll_body` scrolls to a control that takes focus out of sight.

## [0.1.0] - 2026-11-18

### Added

- The first public release of the component library extracted from Canopy: design tokens and
  themes with high-contrast variants, bundled fonts, motion with reduced-motion support, in-code
  illustrations, and the component kit (buttons, fields, menus, overlays, lists, tabs, toasts,
  glass surfaces with the backdrop blur), with a component gallery and a `testkit` feature for
  applications' tests.
- Community files, issue forms, CI (format, clippy, tests, documentation, Rust 1.95, `cargo deny`)
  and Dependabot.

### Changed

- The minimum supported Rust version is 1.95, which egui 0.36.2 requires.

### Fixed

- Broken and private links in the API documentation.

[Unreleased]: https://github.com/NecturaLabs/nectura-ui/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/NecturaLabs/nectura-ui/releases/tag/v0.1.0
