//! Navigation and disclosure: [`Breadcrumb`], [`Tabs`] with
//! [`TabsState`] keyboard logic, [`Accordion`] with [`AccordionState`],
//! [`Pagination`] with the [`pagination_range`] ellipsis computation,
//! and [`Tooltip`] with [`place_tooltip`] geometry.
//!
//! The state types are pure logic with no DOM: feed them key names
//! (`"ArrowRight"`, `"Home"`, …) and indexes, render from the result.
//! That is what makes the keyboard behavior unit-testable natively.

use crate::common::{class_if, classes};
use crate::html::ElementSpec;

/// One breadcrumb step. The last item is rendered as the current page
/// regardless of whether it has an `href`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreadcrumbItem {
    label: String,
    href: Option<String>,
}

impl BreadcrumbItem {
    /// A plain (non-link) step, typically the current page.
    pub fn new(label: impl Into<String>) -> BreadcrumbItem {
        BreadcrumbItem {
            label: label.into(),
            href: None,
        }
    }

    /// A linked step.
    pub fn link(label: impl Into<String>, href: impl Into<String>) -> BreadcrumbItem {
        BreadcrumbItem {
            label: label.into(),
            href: Some(href.into()),
        }
    }
}

/// A breadcrumb trail: `nav > ol`, separators `aria-hidden`, the last
/// item carrying `aria-current="page"`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breadcrumb {
    items: Vec<BreadcrumbItem>,
    aria_label: String,
    separator: String,
    extra_class: Option<String>,
}

impl Breadcrumb {
    /// A trail from these items, labelled "Breadcrumb".
    pub fn new(items: impl IntoIterator<Item = BreadcrumbItem>) -> Breadcrumb {
        Breadcrumb {
            items: items.into_iter().collect(),
            aria_label: "Breadcrumb".to_string(),
            separator: "/".to_string(),
            extra_class: None,
        }
    }

    /// Set the nav's `aria-label` (useful with several nav landmarks).
    pub fn aria_label(mut self, aria_label: impl Into<String>) -> Breadcrumb {
        self.aria_label = aria_label.into();
        self
    }

    /// Set the separator text between items (default `"/"`).
    pub fn separator(mut self, separator: impl Into<String>) -> Breadcrumb {
        self.separator = separator.into();
        self
    }

    /// Add extra classes to the list.
    pub fn class(mut self, class: impl Into<String>) -> Breadcrumb {
        self.extra_class = Some(class.into());
        self
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let mut list = ElementSpec::new("ol").class(classes(&[
            "breadcrumb",
            self.extra_class.as_deref().unwrap_or(""),
        ]));
        let last = self.items.len().saturating_sub(1);
        for (index, item) in self.items.iter().enumerate() {
            let current = index == last;
            let content = if current {
                ElementSpec::new("span")
                    .attr("aria-current", "page")
                    .text(item.label.clone())
            } else if let Some(href) = &item.href {
                ElementSpec::new("a")
                    .class("breadcrumb-link")
                    .attr("href", href)
                    .text(item.label.clone())
            } else {
                ElementSpec::new("span").text(item.label.clone())
            };
            let mut entry = ElementSpec::new("li")
                .class(classes(&[
                    "breadcrumb-item",
                    class_if(current, "is-current"),
                ]))
                .child(content);
            if !current {
                entry = entry.child(
                    ElementSpec::new("span")
                        .class("breadcrumb-separator")
                        .attr("aria-hidden", "true")
                        .text(self.separator.clone()),
                );
            }
            list = list.child(entry);
        }
        ElementSpec::new("nav")
            .attr("aria-label", &self.aria_label)
            .child(list)
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// Selection state for a tab list, with the ARIA keyboard pattern:
/// arrows move (wrapping, skipping disabled tabs), Home/End jump to
/// the first/last enabled tab. Only the selected tab is in the tab
/// order (roving tabindex — see [`TabsState::tabindex`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabsState {
    count: usize,
    disabled: Vec<bool>,
    selected: Option<usize>,
}

impl TabsState {
    /// `count` enabled tabs, the first selected (none when `count` is 0).
    pub fn new(count: usize) -> TabsState {
        TabsState {
            count,
            disabled: vec![false; count],
            selected: if count > 0 { Some(0) } else { None },
        }
    }

    /// Like [`TabsState::new`], with these indexes disabled. Selection
    /// starts on the first enabled tab.
    pub fn with_disabled(count: usize, disabled: impl IntoIterator<Item = usize>) -> TabsState {
        let mut state = TabsState::new(count);
        for index in disabled {
            if index < count {
                state.disabled[index] = true;
            }
        }
        state.selected = state.first_enabled();
        state
    }

    /// How many tabs there are.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The selected index, or `None` when there is no enabled tab.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// Whether tab `index` is disabled (out of range counts as disabled).
    pub fn is_disabled(&self, index: usize) -> bool {
        self.disabled.get(index).copied().unwrap_or(true)
    }

    /// Roving tabindex: 0 for the selected tab, -1 for the rest.
    pub fn tabindex(&self, index: usize) -> i32 {
        if self.selected == Some(index) { 0 } else { -1 }
    }

    fn first_enabled(&self) -> Option<usize> {
        (0..self.count).find(|&index| !self.disabled[index])
    }

    fn last_enabled(&self) -> Option<usize> {
        (0..self.count).rev().find(|&index| !self.disabled[index])
    }

    /// Select tab `index`. Returns false (and changes nothing) when it
    /// is out of range or disabled.
    pub fn select(&mut self, index: usize) -> bool {
        if index < self.count && !self.disabled[index] {
            self.selected = Some(index);
            true
        } else {
            false
        }
    }

    /// Move to the next enabled tab, wrapping around. Returns the new
    /// selection.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<usize> {
        self.step(1)
    }

    /// Move to the previous enabled tab, wrapping around.
    pub fn prev(&mut self) -> Option<usize> {
        self.step(-1)
    }

    fn step(&mut self, direction: isize) -> Option<usize> {
        let current = self.selected?;
        for offset in 1..=self.count {
            let index = (current as isize + direction * offset as isize)
                .rem_euclid(self.count as isize) as usize;
            if !self.disabled[index] {
                self.selected = Some(index);
                return self.selected;
            }
        }
        self.selected
    }

    /// Select the first enabled tab.
    pub fn home(&mut self) -> Option<usize> {
        self.selected = self.first_enabled();
        self.selected
    }

    /// Select the last enabled tab.
    pub fn end(&mut self) -> Option<usize> {
        self.selected = self.last_enabled();
        self.selected
    }

    /// Handle a key by its `KeyboardEvent.key` name: `ArrowRight` /
    /// `ArrowDown` next, `ArrowLeft` / `ArrowUp` previous, `Home`,
    /// `End`. Returns true when the key was handled (so the caller can
    /// `preventDefault`).
    pub fn handle_key(&mut self, key: &str) -> bool {
        match key {
            "ArrowRight" | "ArrowDown" => {
                self.next();
                true
            }
            "ArrowLeft" | "ArrowUp" => {
                self.prev();
                true
            }
            "Home" => {
                self.home();
                true
            }
            "End" => {
                self.end();
                true
            }
            _ => false,
        }
    }
}

/// A tab list. Renders the `tablist` with one `tab` button per label,
/// wired to panel ids derived from the base id; render the panels
/// yourself (or with [`Tabs::panel_spec`]) so content stays yours.
/// Tab buttons carry `data-index` for event delegation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tabs {
    labels: Vec<String>,
    state: TabsState,
    base_id: String,
    extra_class: Option<String>,
}

impl Tabs {
    /// Tabs with these labels, first selected, base id `"tabs"`.
    pub fn new(labels: impl IntoIterator<Item = impl Into<String>>) -> Tabs {
        let labels: Vec<String> = labels.into_iter().map(Into::into).collect();
        let state = TabsState::new(labels.len());
        Tabs {
            labels,
            state,
            base_id: "tabs".to_string(),
            extra_class: None,
        }
    }

    /// Use an existing state (e.g. one you keep across renders and
    /// drive with [`TabsState::handle_key`]). Its count should match
    /// the label count; extra labels render unselected.
    pub fn state(mut self, state: TabsState) -> Tabs {
        self.state = state;
        self
    }

    /// Select this tab initially (ignored when disabled/out of range).
    pub fn selected(mut self, index: usize) -> Tabs {
        self.state.select(index);
        self
    }

    /// Disable these tab indexes.
    pub fn disabled(mut self, disabled: impl IntoIterator<Item = usize>) -> Tabs {
        let selected = self.state.selected();
        self.state = TabsState::with_disabled(self.labels.len(), disabled);
        if let Some(selected) = selected {
            self.state.select(selected);
        }
        self
    }

    /// Set the base id for tab/panel ids (default `"tabs"`).
    pub fn base_id(mut self, base_id: impl Into<String>) -> Tabs {
        self.base_id = base_id.into();
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Tabs {
        self.extra_class = Some(class.into());
        self
    }

    /// The id of tab `index`: `"{base}-tab-{index}"`.
    pub fn tab_id(&self, index: usize) -> String {
        format!("{}-tab-{index}", self.base_id)
    }

    /// The id of panel `index`: `"{base}-panel-{index}"`.
    pub fn panel_id(&self, index: usize) -> String {
        format!("{}-panel-{index}", self.base_id)
    }

    /// The element description of the tab list.
    pub fn spec(&self) -> ElementSpec {
        let mut list = ElementSpec::new("div")
            .class("tab-list")
            .attr("role", "tablist");
        for (index, label) in self.labels.iter().enumerate() {
            let selected = self.state.selected() == Some(index);
            list = list.child(
                ElementSpec::new("button")
                    .class(classes(&["tab", class_if(selected, "is-active")]))
                    .attr("type", "button")
                    .attr("role", "tab")
                    .attr("id", self.tab_id(index))
                    .attr("aria-selected", if selected { "true" } else { "false" })
                    .attr("aria-controls", self.panel_id(index))
                    .attr("tabindex", self.state.tabindex(index))
                    .attr("data-index", index)
                    .bool_attr("disabled", self.state.is_disabled(index))
                    .text(label.clone()),
            );
        }
        ElementSpec::new("div")
            .class(classes(&[
                "tabs",
                self.extra_class.as_deref().unwrap_or(""),
            ]))
            .child(list)
    }

    /// A `tabpanel` element for `index` with text content, hidden
    /// unless that tab is selected.
    pub fn panel_spec(&self, index: usize, content: impl Into<String>) -> ElementSpec {
        ElementSpec::new("div")
            .class("tab-panel")
            .attr("role", "tabpanel")
            .attr("id", self.panel_id(index))
            .attr("aria-labelledby", self.tab_id(index))
            .bool_attr("hidden", self.state.selected() != Some(index))
            .text(content.into())
    }

    /// Render the tab list to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// Open/closed state for an accordion. In single mode (the default)
/// opening one section closes the others; in multiple mode sections
/// toggle independently.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionState {
    open: Vec<bool>,
    multiple: bool,
}

impl AccordionState {
    /// `count` closed sections; `multiple` allows several open at once.
    pub fn new(count: usize, multiple: bool) -> AccordionState {
        AccordionState {
            open: vec![false; count],
            multiple,
        }
    }

    /// How many sections there are.
    pub fn count(&self) -> usize {
        self.open.len()
    }

    /// Whether several sections may be open at once.
    pub fn multiple(&self) -> bool {
        self.multiple
    }

    /// Whether section `index` is open (out of range: false).
    pub fn is_open(&self, index: usize) -> bool {
        self.open.get(index).copied().unwrap_or(false)
    }

    /// The indexes of the open sections, ascending.
    pub fn open_indices(&self) -> Vec<usize> {
        self.open
            .iter()
            .enumerate()
            .filter(|(_, open)| **open)
            .map(|(index, _)| index)
            .collect()
    }

    /// Open section `index` (closing the others in single mode).
    /// Returns false when out of range.
    pub fn open(&mut self, index: usize) -> bool {
        if index >= self.open.len() {
            return false;
        }
        if !self.multiple {
            self.open.iter_mut().for_each(|open| *open = false);
        }
        self.open[index] = true;
        true
    }

    /// Close section `index`. Returns false when out of range.
    pub fn close(&mut self, index: usize) -> bool {
        if index >= self.open.len() {
            return false;
        }
        self.open[index] = false;
        true
    }

    /// Toggle section `index`; returns whether it is open afterwards.
    pub fn toggle(&mut self, index: usize) -> bool {
        if self.is_open(index) {
            self.close(index);
            false
        } else {
            self.open(index)
        }
    }

    /// Close every section.
    pub fn close_all(&mut self) {
        self.open.iter_mut().for_each(|open| *open = false);
    }
}

/// One accordion section: a title (the trigger button) and body text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionItem {
    title: String,
    body: String,
}

impl AccordionItem {
    /// A section with this title and body text.
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> AccordionItem {
        AccordionItem {
            title: title.into(),
            body: body.into(),
        }
    }
}

/// An accordion. Triggers carry `data-index` for event delegation and
/// `aria-expanded`/`aria-controls`; closed panels render `hidden`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accordion {
    items: Vec<AccordionItem>,
    state: AccordionState,
    base_id: String,
    extra_class: Option<String>,
}

impl Accordion {
    /// An accordion of these sections, all closed, single-open mode.
    pub fn new(items: impl IntoIterator<Item = AccordionItem>) -> Accordion {
        let items: Vec<AccordionItem> = items.into_iter().collect();
        let state = AccordionState::new(items.len(), false);
        Accordion {
            items,
            state,
            base_id: "accordion".to_string(),
            extra_class: None,
        }
    }

    /// Use an existing state (kept across renders, toggled by your
    /// event handlers).
    pub fn state(mut self, state: AccordionState) -> Accordion {
        self.state = state;
        self
    }

    /// Allow several sections open at once.
    pub fn multiple(mut self, multiple: bool) -> Accordion {
        let open = self.state.open_indices();
        self.state = AccordionState::new(self.items.len(), multiple);
        for index in open {
            self.state.open(index);
        }
        self
    }

    /// Open this section initially.
    pub fn open(mut self, index: usize) -> Accordion {
        self.state.open(index);
        self
    }

    /// Set the base id for trigger/panel ids (default `"accordion"`).
    pub fn base_id(mut self, base_id: impl Into<String>) -> Accordion {
        self.base_id = base_id.into();
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Accordion {
        self.extra_class = Some(class.into());
        self
    }

    /// The element description.
    pub fn spec(&self) -> ElementSpec {
        let mut spec = ElementSpec::new("div").class(classes(&[
            "accordion",
            self.extra_class.as_deref().unwrap_or(""),
        ]));
        for (index, item) in self.items.iter().enumerate() {
            let open = self.state.is_open(index);
            let trigger_id = format!("{}-trigger-{index}", self.base_id);
            let panel_id = format!("{}-panel-{index}", self.base_id);
            spec = spec.child(
                ElementSpec::new("div")
                    .class(classes(&["accordion-item", class_if(open, "is-open")]))
                    .child(
                        ElementSpec::new("h3").class("accordion-header").child(
                            ElementSpec::new("button")
                                .class("accordion-trigger")
                                .attr("type", "button")
                                .attr("id", &trigger_id)
                                .attr("aria-expanded", if open { "true" } else { "false" })
                                .attr("aria-controls", &panel_id)
                                .attr("data-index", index)
                                .text(item.title.clone()),
                        ),
                    )
                    .child(
                        ElementSpec::new("div")
                            .class("accordion-panel")
                            .attr("role", "region")
                            .attr("id", &panel_id)
                            .attr("aria-labelledby", &trigger_id)
                            .bool_attr("hidden", !open)
                            .child(ElementSpec::new("p").text(item.body.clone())),
                    ),
            );
        }
        spec
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// One entry of a pagination range: a page number or an ellipsis gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PageItem {
    /// A page number (1-based).
    Page(u32),
    /// A collapsed run of pages.
    Ellipsis,
}

/// The page numbers to show for `current` out of `total` pages, with
/// `sibling_count` pages on each side of the current one and the first
/// and last page always present. Gaps collapse to one
/// [`PageItem::Ellipsis`]; a gap of exactly one page shows that page
/// instead. Near the edges the window extends so the control keeps a
/// stable width.
///
/// ```
/// use rediv_ui::{pagination_range, PageItem};
///
/// assert_eq!(
///     pagination_range(5, 10, 1),
///     vec![
///         PageItem::Page(1),
///         PageItem::Ellipsis,
///         PageItem::Page(4),
///         PageItem::Page(5),
///         PageItem::Page(6),
///         PageItem::Ellipsis,
///         PageItem::Page(10),
///     ]
/// );
/// ```
pub fn pagination_range(current: u32, total: u32, sibling_count: u32) -> Vec<PageItem> {
    if total == 0 {
        return Vec::new();
    }
    let current = current.clamp(1, total);
    // Window around the current page, extended near the edges.
    let mut start = current.saturating_sub(sibling_count).max(1);
    let mut end = current.saturating_add(sibling_count).min(total);
    let window = sibling_count.saturating_mul(2).saturating_add(3); // siblings + current + edge slack
    if start <= 3 {
        start = 1;
        end = end.max(window.min(total));
    }
    if end.saturating_add(2) >= total {
        end = total;
        start = start.min(total.saturating_sub(window - 1).max(1));
    }
    let mut pages: Vec<u32> = vec![1];
    for page in start..=end {
        if page != 1 && page != total {
            pages.push(page);
        }
    }
    if total > 1 {
        pages.push(total);
    }
    pages.sort_unstable();
    pages.dedup();

    let mut items = Vec::new();
    let mut previous: Option<u32> = None;
    for page in pages {
        if let Some(previous) = previous {
            match page - previous {
                2 => items.push(PageItem::Page(previous + 1)),
                gap if gap > 2 => items.push(PageItem::Ellipsis),
                _ => {}
            }
        }
        items.push(PageItem::Page(page));
        previous = Some(page);
    }
    items
}

/// A pagination control: previous/next plus the [`pagination_range`]
/// pages. By default pages are `<button>`s carrying `data-page` (for
/// in-app navigation); with [`Pagination::href_pattern`] they become
/// links, `{page}` replaced by the page number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pagination {
    current: u32,
    total: u32,
    sibling_count: u32,
    href_pattern: Option<String>,
    extra_class: Option<String>,
}

impl Pagination {
    /// Page `current` of `total` (both clamped into range when
    /// rendered), one sibling on each side.
    pub fn new(current: u32, total: u32) -> Pagination {
        Pagination {
            current,
            total,
            sibling_count: 1,
            href_pattern: None,
            extra_class: None,
        }
    }

    /// Pages shown on each side of the current one (default 1).
    pub fn sibling_count(mut self, sibling_count: u32) -> Pagination {
        self.sibling_count = sibling_count;
        self
    }

    /// Render links with this href pattern, e.g. `"/items?page={page}"`.
    pub fn href_pattern(mut self, href_pattern: impl Into<String>) -> Pagination {
        self.href_pattern = Some(href_pattern.into());
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Pagination {
        self.extra_class = Some(class.into());
        self
    }

    /// The current page, clamped into `1..=total` (1 when total is 0).
    pub fn current(&self) -> u32 {
        if self.total == 0 {
            1
        } else {
            self.current.clamp(1, self.total)
        }
    }

    /// Whether there is a previous page.
    pub fn has_prev(&self) -> bool {
        self.current() > 1
    }

    /// Whether there is a next page.
    pub fn has_next(&self) -> bool {
        self.current() < self.total
    }

    fn page_element(
        &self,
        page: u32,
        label: String,
        aria_label: Option<&str>,
        active: bool,
        disabled: bool,
    ) -> ElementSpec {
        let class = classes(&[
            "page-link",
            class_if(active, "is-active"),
            class_if(disabled, "is-disabled"),
        ]);
        let spec = match &self.href_pattern {
            Some(pattern) if !disabled => ElementSpec::new("a")
                .class(class)
                .attr("href", pattern.replace("{page}", &page.to_string())),
            Some(_) => ElementSpec::new("a")
                .class(class)
                .attr("aria-disabled", "true"),
            None => ElementSpec::new("button")
                .class(class)
                .attr("type", "button")
                .bool_attr("disabled", disabled),
        };
        let spec = spec.attr("data-page", page);
        let spec = match aria_label {
            Some(aria_label) => spec.attr("aria-label", aria_label),
            None => spec,
        };
        let spec = if active {
            spec.attr("aria-current", "page")
        } else {
            spec
        };
        spec.text(label)
    }

    /// The element description. With `total` 0 this is an empty nav.
    pub fn spec(&self) -> ElementSpec {
        let current = self.current();
        let mut list = ElementSpec::new("ul").class("pagination-list");
        if self.total > 0 {
            list = list.child(ElementSpec::new("li").child(self.page_element(
                current.saturating_sub(1).max(1),
                "‹".to_string(),
                Some("Previous page"),
                false,
                !self.has_prev(),
            )));
            for item in pagination_range(current, self.total, self.sibling_count) {
                let entry = match item {
                    PageItem::Page(page) => ElementSpec::new("li").child(self.page_element(
                        page,
                        page.to_string(),
                        None,
                        page == current,
                        false,
                    )),
                    PageItem::Ellipsis => ElementSpec::new("li").child(
                        ElementSpec::new("span")
                            .class("page-ellipsis")
                            .attr("aria-hidden", "true")
                            .text("…"),
                    ),
                };
                list = list.child(entry);
            }
            list = list.child(ElementSpec::new("li").child(self.page_element(
                (current + 1).min(self.total),
                "›".to_string(),
                Some("Next page"),
                false,
                !self.has_next(),
            )));
        }
        ElementSpec::new("nav")
            .class(classes(&[
                "pagination",
                self.extra_class.as_deref().unwrap_or(""),
            ]))
            .attr("aria-label", "Pagination")
            .child(list)
    }

    /// Render to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}

/// Which side of its anchor a tooltip sits on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Placement {
    /// Above the anchor (the default).
    #[default]
    Top,
    /// Below the anchor.
    Bottom,
    /// Left of the anchor.
    Left,
    /// Right of the anchor.
    Right,
}

impl Placement {
    /// The class-name suffix: `"top"`, `"bottom"`, `"left"`, `"right"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Placement::Top => "top",
            Placement::Bottom => "bottom",
            Placement::Left => "left",
            Placement::Right => "right",
        }
    }

    /// The placement on the opposite side (the flip target).
    pub fn opposite(&self) -> Placement {
        match self {
            Placement::Top => Placement::Bottom,
            Placement::Bottom => Placement::Top,
            Placement::Left => Placement::Right,
            Placement::Right => Placement::Left,
        }
    }
}

/// An axis-aligned rectangle, e.g. an anchor's bounding box or the
/// viewport, in CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

impl Rect {
    /// A rectangle from its corner and size.
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    /// Right edge.
    pub fn right(&self) -> f64 {
        self.x + self.width
    }

    /// Bottom edge.
    pub fn bottom(&self) -> f64 {
        self.y + self.height
    }
}

/// A width/height pair, e.g. a tooltip's measured size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size2 {
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

/// The result of [`place_tooltip`]: final placement (possibly flipped)
/// and the tooltip's top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipPosition {
    /// The placement actually used.
    pub placement: Placement,
    /// Left edge of the tooltip.
    pub x: f64,
    /// Top edge of the tooltip.
    pub y: f64,
}

/// Position a tooltip of `size` next to `anchor`, preferring
/// `preferred` placement with `gap` pixels between them. When the
/// preferred side does not fit inside `viewport` but the opposite
/// side does, it flips; the result is then clamped into the viewport
/// on both axes. Pure geometry — measure the DOM yourself and feed
/// the numbers in.
pub fn place_tooltip(
    anchor: Rect,
    size: Size2,
    viewport: Rect,
    preferred: Placement,
    gap: f64,
) -> TooltipPosition {
    let fits = |placement: Placement| match placement {
        Placement::Top => anchor.y - gap - size.height >= viewport.y,
        Placement::Bottom => anchor.bottom() + gap + size.height <= viewport.bottom(),
        Placement::Left => anchor.x - gap - size.width >= viewport.x,
        Placement::Right => anchor.right() + gap + size.width <= viewport.right(),
    };
    let placement = if fits(preferred) || !fits(preferred.opposite()) {
        preferred
    } else {
        preferred.opposite()
    };
    let (x, y) = match placement {
        Placement::Top => (
            anchor.x + (anchor.width - size.width) / 2.0,
            anchor.y - gap - size.height,
        ),
        Placement::Bottom => (
            anchor.x + (anchor.width - size.width) / 2.0,
            anchor.bottom() + gap,
        ),
        Placement::Left => (
            anchor.x - gap - size.width,
            anchor.y + (anchor.height - size.height) / 2.0,
        ),
        Placement::Right => (
            anchor.right() + gap,
            anchor.y + (anchor.height - size.height) / 2.0,
        ),
    };
    TooltipPosition {
        placement,
        x: x.clamp(viewport.x, (viewport.right() - size.width).max(viewport.x)),
        y: y.clamp(
            viewport.y,
            (viewport.bottom() - size.height).max(viewport.y),
        ),
    }
}

/// A tooltip label. On its own it is just the floating element;
/// [`Tooltip::wrap`] pairs it with a trigger for the CSS-only hover
/// behavior in the component stylesheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tooltip {
    text: String,
    placement: Placement,
    id: Option<String>,
    extra_class: Option<String>,
}

impl Tooltip {
    /// A tooltip above its anchor with this text.
    pub fn new(text: impl Into<String>) -> Tooltip {
        Tooltip {
            text: text.into(),
            placement: Placement::Top,
            id: None,
            extra_class: None,
        }
    }

    /// Set the preferred placement.
    pub fn placement(mut self, placement: Placement) -> Tooltip {
        self.placement = placement;
        self
    }

    /// Set the `id`, so the trigger can point at it with
    /// `aria-describedby`.
    pub fn id(mut self, id: impl Into<String>) -> Tooltip {
        self.id = Some(id.into());
        self
    }

    /// Add extra classes.
    pub fn class(mut self, class: impl Into<String>) -> Tooltip {
        self.extra_class = Some(class.into());
        self
    }

    /// The tooltip element itself (`role="tooltip"`).
    pub fn spec(&self) -> ElementSpec {
        let spec = ElementSpec::new("span")
            .class(classes(&[
                &format!("tooltip tooltip-{}", self.placement.as_str()),
                self.extra_class.as_deref().unwrap_or(""),
            ]))
            .attr("role", "tooltip");
        let spec = match &self.id {
            Some(id) => spec.attr("id", id),
            None => spec,
        };
        spec.text(self.text.clone())
    }

    /// Wrap a trigger element: `span.tooltip-wrap > trigger + tooltip`.
    /// The stylesheet shows the tooltip on hover/focus-within.
    pub fn wrap(&self, trigger: ElementSpec) -> ElementSpec {
        ElementSpec::new("span")
            .class("tooltip-wrap")
            .child(trigger)
            .child(self.spec())
    }

    /// Render the tooltip element to an HTML string.
    pub fn to_html(&self) -> String {
        self.spec().to_html()
    }
}
