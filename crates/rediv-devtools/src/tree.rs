//! The component tree registry: who is mounted, under whom, with what
//! props/state snapshot.
//!
//! Instrumentation code registers a component when it mounts, updates
//! its snapshot when it re-renders, and unregisters it when it unmounts.
//! The registry then answers the questions a devtools panel asks: what
//! does the tree look like, where is `Counter`, which siblings share a
//! key, which list items forgot theirs.

use std::collections::HashSet;
use std::fmt;

use crate::snapshot::Snapshot;

/// Identifier of a registered component, chosen by the caller (a hook
/// slot address, a counter, a hash of the mount path — anything stable
/// for the component's lifetime).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ComponentId(pub u64);

impl fmt::Display for ComponentId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "#{}", self.0)
    }
}

impl From<u64> for ComponentId {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

/// One mounted component as devtools sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct ComponentInfo {
    /// Caller-chosen stable id.
    pub id: ComponentId,
    /// Display name, e.g. `Counter`.
    pub name: String,
    /// Parent component, or `None` for a root.
    pub parent: Option<ComponentId>,
    /// List key, when the component is rendered from a keyed list.
    pub key: Option<String>,
    /// Whether this component is an item of a dynamic list, in which
    /// case a missing [`ComponentInfo::key`] is reported as a warning.
    pub in_list: bool,
    /// Latest props snapshot.
    pub props: Snapshot,
    /// Latest local-state snapshot.
    pub state: Snapshot,
    /// Injected mount timestamp in milliseconds, if recorded.
    pub mounted_at_ms: Option<f64>,
}

impl ComponentInfo {
    /// A component with no key, empty snapshots and no mount time.
    pub fn new(
        id: impl Into<ComponentId>,
        name: impl Into<String>,
        parent: Option<ComponentId>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            parent,
            key: None,
            in_list: false,
            props: Snapshot::new(),
            state: Snapshot::new(),
            mounted_at_ms: None,
        }
    }

    /// Set the list key.
    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Mark this component as an item of a dynamic list.
    pub fn in_list(mut self, in_list: bool) -> Self {
        self.in_list = in_list;
        self
    }

    /// Set the props snapshot.
    pub fn with_props(mut self, props: Snapshot) -> Self {
        self.props = props;
        self
    }

    /// Set the state snapshot.
    pub fn with_state(mut self, state: Snapshot) -> Self {
        self.state = state;
        self
    }

    /// Record the injected mount timestamp in milliseconds.
    pub fn mounted_at(mut self, at_ms: f64) -> Self {
        self.mounted_at_ms = Some(at_ms);
        self
    }
}

/// A structural problem found in the registered tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeWarning {
    /// Two or more siblings share the same key; keyed reconciliation
    /// cannot tell them apart.
    DuplicateKey {
        /// The shared parent (`None` for roots).
        parent: Option<ComponentId>,
        /// The duplicated key.
        key: String,
        /// The sibling ids carrying the key, in registration order.
        ids: Vec<ComponentId>,
    },
    /// A component marked [`ComponentInfo::in_list`] has no key.
    MissingKey {
        /// The list item without a key.
        id: ComponentId,
        /// Its display name.
        name: String,
        /// Its parent, if any.
        parent: Option<ComponentId>,
    },
    /// The recorded parent is not registered (unmounted earlier, or
    /// never registered). The component is treated as a root.
    OrphanParent {
        /// The component whose parent is missing.
        id: ComponentId,
        /// The missing parent id.
        parent: ComponentId,
    },
    /// Following parent links from this component loops back on itself.
    ParentCycle {
        /// A component on the cycle.
        id: ComponentId,
    },
}

impl fmt::Display for TreeWarning {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateKey { parent, key, ids } => {
                let parent = parent.map_or_else(|| "root".to_string(), |id| id.to_string());
                let ids = ids
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(formatter, "duplicate key {key:?} under {parent}: {ids}")
            }
            Self::MissingKey { id, name, parent } => {
                let parent = parent.map_or_else(|| "root".to_string(), |id| id.to_string());
                write!(
                    formatter,
                    "list item {name} ({id}) under {parent} has no key"
                )
            }
            Self::OrphanParent { id, parent } => {
                write!(formatter, "component {id} has unregistered parent {parent}")
            }
            Self::ParentCycle { id } => {
                write!(formatter, "parent chain of {id} contains a cycle")
            }
        }
    }
}

/// The registry of currently mounted components.
///
/// Registration order is preserved and defines sibling order. All
/// traversals are cycle-safe: a component whose parent chain loops (a
/// bug in the instrumentation, reported by [`ComponentTree::warnings`])
/// is visited once instead of hanging the panel.
#[derive(Clone, Debug, Default)]
pub struct ComponentTree {
    components: Vec<ComponentInfo>,
}

impl ComponentTree {
    /// An empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a mounted component. Returns `false` (and changes
    /// nothing) when the id is already registered — use
    /// [`ComponentTree::update`] or [`ComponentTree::upsert`] for
    /// re-renders.
    pub fn register(&mut self, info: ComponentInfo) -> bool {
        if self.contains(info.id) {
            return false;
        }
        self.components.push(info);
        true
    }

    /// Replace the record for an already-registered id, keeping its
    /// position. Returns `false` when the id is unknown.
    pub fn update(&mut self, info: ComponentInfo) -> bool {
        if let Some(existing) = self.components.iter_mut().find(|c| c.id == info.id) {
            *existing = info;
            true
        } else {
            false
        }
    }

    /// Register or replace, whichever applies. Returns `true` when an
    /// existing record was replaced.
    pub fn upsert(&mut self, info: ComponentInfo) -> bool {
        if self.update(info.clone()) {
            true
        } else {
            self.register(info);
            false
        }
    }

    /// Unregister a component and its whole subtree (unmounting a
    /// parent unmounts its children). Returns how many records were
    /// removed; `0` when the id was unknown.
    pub fn unregister(&mut self, id: ComponentId) -> usize {
        if !self.contains(id) {
            return 0;
        }
        let mut remove: HashSet<ComponentId> = HashSet::new();
        let mut stack = vec![id];
        while let Some(current) = stack.pop() {
            if remove.insert(current) {
                stack.extend(
                    self.components
                        .iter()
                        .filter(|c| c.parent == Some(current))
                        .map(|c| c.id),
                );
            }
        }
        let before = self.components.len();
        self.components.retain(|c| !remove.contains(&c.id));
        before - self.components.len()
    }

    /// Remove every component.
    pub fn clear(&mut self) {
        self.components.clear();
    }

    /// Number of registered components.
    pub fn len(&self) -> usize {
        self.components.len()
    }

    /// Whether nothing is registered.
    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
    }

    /// Whether `id` is registered.
    pub fn contains(&self, id: ComponentId) -> bool {
        self.components.iter().any(|c| c.id == id)
    }

    /// The record for `id`, if registered.
    pub fn get(&self, id: ComponentId) -> Option<&ComponentInfo> {
        self.components.iter().find(|c| c.id == id)
    }

    /// Mutable access to the record for `id`, if registered.
    pub fn get_mut(&mut self, id: ComponentId) -> Option<&mut ComponentInfo> {
        self.components.iter_mut().find(|c| c.id == id)
    }

    /// All records, in registration order.
    pub fn all(&self) -> &[ComponentInfo] {
        &self.components
    }

    /// Replace the props snapshot of `id`. `false` when unknown.
    pub fn update_props(&mut self, id: ComponentId, props: Snapshot) -> bool {
        match self.get_mut(id) {
            Some(info) => {
                info.props = props;
                true
            }
            None => false,
        }
    }

    /// Replace the state snapshot of `id`. `false` when unknown.
    pub fn update_state(&mut self, id: ComponentId, state: Snapshot) -> bool {
        match self.get_mut(id) {
            Some(info) => {
                info.state = state;
                true
            }
            None => false,
        }
    }

    fn is_root(&self, info: &ComponentInfo) -> bool {
        match info.parent {
            None => true,
            Some(parent) => !self.contains(parent),
        }
    }

    /// Root components (no parent, or parent not registered), in
    /// registration order.
    pub fn roots(&self) -> Vec<&ComponentInfo> {
        self.components.iter().filter(|c| self.is_root(c)).collect()
    }

    /// Direct children of `id`, in registration order.
    pub fn children_of(&self, id: ComponentId) -> Vec<&ComponentInfo> {
        self.components
            .iter()
            .filter(|c| c.parent == Some(id))
            .collect()
    }

    /// The parent record of `id`, if both are registered.
    pub fn parent_of(&self, id: ComponentId) -> Option<&ComponentInfo> {
        self.get(id)?.parent.and_then(|parent| self.get(parent))
    }

    /// Ancestors of `id`, nearest parent first. Stops at a missing
    /// parent or before repeating a component on a cycle.
    pub fn ancestors(&self, id: ComponentId) -> Vec<&ComponentInfo> {
        let mut result = Vec::new();
        let mut seen: HashSet<ComponentId> = HashSet::from([id]);
        let mut current = self.get(id).and_then(|info| info.parent);
        while let Some(parent_id) = current {
            if !seen.insert(parent_id) {
                break;
            }
            let Some(parent) = self.get(parent_id) else {
                break;
            };
            result.push(parent);
            current = parent.parent;
        }
        result
    }

    /// Depth of `id` (roots are `0`), or `None` when unregistered.
    pub fn depth(&self, id: ComponentId) -> Option<usize> {
        self.get(id)?;
        Some(self.ancestors(id).len())
    }

    /// Descendants of `id` in pre-order (a child before its own
    /// children), excluding `id` itself.
    pub fn descendants(&self, id: ComponentId) -> Vec<&ComponentInfo> {
        let mut result = Vec::new();
        let mut seen: HashSet<ComponentId> = HashSet::from([id]);
        self.collect_descendants(id, &mut seen, &mut result);
        result
    }

    fn collect_descendants<'a>(
        &'a self,
        id: ComponentId,
        seen: &mut HashSet<ComponentId>,
        result: &mut Vec<&'a ComponentInfo>,
    ) {
        for child in self.children_of(id) {
            if seen.insert(child.id) {
                result.push(child);
                self.collect_descendants(child.id, seen, result);
            }
        }
    }

    /// Every component in pre-order from the roots. Components trapped
    /// in a parent cycle (unreachable from any root) are appended in
    /// registration order so nothing is silently hidden.
    pub fn traversal(&self) -> Vec<&ComponentInfo> {
        let mut result = Vec::new();
        let mut seen: HashSet<ComponentId> = HashSet::new();
        for root in self.roots() {
            if seen.insert(root.id) {
                result.push(root);
                self.collect_descendants(root.id, &mut seen, &mut result);
            }
        }
        for info in &self.components {
            if seen.insert(info.id) {
                result.push(info);
            }
        }
        result
    }

    /// All components with exactly this name, in registration order.
    pub fn find_by_name(&self, name: &str) -> Vec<&ComponentInfo> {
        self.components.iter().filter(|c| c.name == name).collect()
    }

    /// The first component with this name, if any.
    pub fn find_first_by_name(&self, name: &str) -> Option<&ComponentInfo> {
        self.components.iter().find(|c| c.name == name)
    }

    /// All components whose name contains `needle` (case-insensitive).
    pub fn search(&self, needle: &str) -> Vec<&ComponentInfo> {
        let needle = needle.to_lowercase();
        self.components
            .iter()
            .filter(|c| c.name.to_lowercase().contains(&needle))
            .collect()
    }

    /// How many mounted components share each name, most common first
    /// (ties broken by name).
    pub fn count_by_name(&self) -> Vec<(String, usize)> {
        let mut counts: Vec<(String, usize)> = Vec::new();
        for info in &self.components {
            if let Some(entry) = counts.iter_mut().find(|(name, _)| *name == info.name) {
                entry.1 += 1;
            } else {
                counts.push((info.name.clone(), 1));
            }
        }
        counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        counts
    }

    /// Structural warnings: duplicate sibling keys, list items without
    /// keys, orphan parents and parent cycles.
    pub fn warnings(&self) -> Vec<TreeWarning> {
        let mut warnings = Vec::new();

        // Duplicate keys among siblings (same parent, roots included).
        let mut groups: Vec<(Option<ComponentId>, &str, Vec<ComponentId>)> = Vec::new();
        for info in &self.components {
            let Some(key) = info.key.as_deref() else {
                continue;
            };
            if let Some(group) = groups
                .iter_mut()
                .find(|(parent, existing, _)| *parent == info.parent && *existing == key)
            {
                group.2.push(info.id);
            } else {
                groups.push((info.parent, key, vec![info.id]));
            }
        }
        for (parent, key, ids) in groups {
            if ids.len() > 1 {
                warnings.push(TreeWarning::DuplicateKey {
                    parent,
                    key: key.to_string(),
                    ids,
                });
            }
        }

        for info in &self.components {
            if info.in_list && info.key.is_none() {
                warnings.push(TreeWarning::MissingKey {
                    id: info.id,
                    name: info.name.clone(),
                    parent: info.parent,
                });
            }
            if let Some(parent) = info.parent {
                if !self.contains(parent) {
                    warnings.push(TreeWarning::OrphanParent {
                        id: info.id,
                        parent,
                    });
                }
            }
            // A cycle exists when walking parents revisits a component.
            let mut seen: HashSet<ComponentId> = HashSet::from([info.id]);
            let mut current = info.parent;
            let mut cyclic = false;
            while let Some(parent_id) = current {
                if !seen.insert(parent_id) {
                    cyclic = true;
                    break;
                }
                current = self.get(parent_id).and_then(|parent| parent.parent);
            }
            if cyclic {
                warnings.push(TreeWarning::ParentCycle { id: info.id });
            }
        }
        warnings
    }

    /// Indented text rendering of the tree, e.g.
    ///
    /// ```text
    /// App (#1)
    ///   Counter (#2) key="main" props={start=0} state={count=3}
    /// ```
    ///
    /// Props/state are only shown when non-empty.
    pub fn pretty_print(&self) -> String {
        if self.components.is_empty() {
            return "(no components registered)".to_string();
        }
        let mut lines = Vec::new();
        let mut seen: HashSet<ComponentId> = HashSet::new();
        for root in self.roots() {
            self.print_subtree(root, 0, &mut seen, &mut lines);
        }
        for info in &self.components {
            if !seen.contains(&info.id) {
                self.print_subtree(info, 0, &mut seen, &mut lines);
            }
        }
        lines.join("\n")
    }

    fn print_subtree(
        &self,
        info: &ComponentInfo,
        depth: usize,
        seen: &mut HashSet<ComponentId>,
        lines: &mut Vec<String>,
    ) {
        if !seen.insert(info.id) {
            return;
        }
        let mut line = format!("{}{} ({})", "  ".repeat(depth), info.name, info.id);
        if let Some(key) = &info.key {
            line.push_str(&format!(" key={key:?}"));
        }
        if !info.props.is_empty() {
            line.push_str(&format!(" props={}", info.props.format_inline()));
        }
        if !info.state.is_empty() {
            line.push_str(&format!(" state={}", info.state.format_inline()));
        }
        lines.push(line);
        for child in self.children_of(info.id) {
            self.print_subtree(child, depth + 1, seen, lines);
        }
    }
}

/// A plain, inspectable node tree: the native shape a runtime `Node`
/// (or any other UI tree) is converted into for inspection.
///
/// The wasm bridge builds these from Rediv's runtime `Node`; native
/// code can build them by hand or from its own tree type.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeSnapshot {
    /// What sort of node this is: `element`, `text`, `fragment`,
    /// `keyed`, `style`, `empty`, or a caller-defined kind.
    pub kind: String,
    /// Display label: a tag name, text content, a component name…
    pub label: String,
    /// List key, if the node carries one.
    pub key: Option<String>,
    /// Attributes / props as a snapshot.
    pub attributes: Snapshot,
    /// Child nodes, in order.
    pub children: Vec<NodeSnapshot>,
}

impl NodeSnapshot {
    /// A leaf node with no key, attributes or children.
    pub fn new(kind: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            label: label.into(),
            key: None,
            attributes: Snapshot::new(),
            children: Vec::new(),
        }
    }

    /// Set the key.
    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Set the attributes.
    pub fn with_attributes(mut self, attributes: Snapshot) -> Self {
        self.attributes = attributes;
        self
    }

    /// Append a child.
    pub fn with_child(mut self, child: NodeSnapshot) -> Self {
        self.children.push(child);
        self
    }

    /// Total nodes in this subtree, including this node.
    pub fn node_count(&self) -> usize {
        1 + self
            .children
            .iter()
            .map(NodeSnapshot::node_count)
            .sum::<usize>()
    }

    /// Deepest nesting below this node (`0` for a leaf).
    pub fn max_depth(&self) -> usize {
        self.children
            .iter()
            .map(|child| child.max_depth() + 1)
            .max()
            .unwrap_or(0)
    }

    /// All nodes in this subtree (including this one) with this label,
    /// in pre-order.
    pub fn find_by_label<'a>(&'a self, label: &str) -> Vec<&'a NodeSnapshot> {
        let mut result = Vec::new();
        self.collect_by_label(label, &mut result);
        result
    }

    fn collect_by_label<'a>(&'a self, label: &str, result: &mut Vec<&'a NodeSnapshot>) {
        if self.label == label {
            result.push(self);
        }
        for child in &self.children {
            child.collect_by_label(label, result);
        }
    }

    /// Indented text rendering, one node per line.
    pub fn pretty_print(&self) -> String {
        let mut lines = Vec::new();
        self.print_into(0, &mut lines);
        lines.join("\n")
    }

    fn print_into(&self, depth: usize, lines: &mut Vec<String>) {
        let mut line = format!("{}{} [{}]", "  ".repeat(depth), self.label, self.kind);
        if let Some(key) = &self.key {
            line.push_str(&format!(" key={key:?}"));
        }
        if !self.attributes.is_empty() {
            line.push_str(&format!(" {}", self.attributes.format_inline()));
        }
        lines.push(line);
        for child in &self.children {
            child.print_into(depth + 1, lines);
        }
    }

    /// Flatten into a [`ComponentTree`], assigning ids `1, 2, 3, …` in
    /// pre-order and carrying labels, keys and attributes (as props)
    /// over. Useful to run the registry's warnings/search on a
    /// converted runtime tree.
    pub fn to_component_tree(&self) -> ComponentTree {
        let mut tree = ComponentTree::new();
        let mut next_id = 1_u64;
        self.register_into(&mut tree, None, &mut next_id);
        tree
    }

    fn register_into(
        &self,
        tree: &mut ComponentTree,
        parent: Option<ComponentId>,
        next_id: &mut u64,
    ) {
        let id = ComponentId(*next_id);
        *next_id += 1;
        let mut info =
            ComponentInfo::new(id, self.label.clone(), parent).with_props(self.attributes.clone());
        if let Some(key) = &self.key {
            info = info.with_key(key.clone());
        }
        tree.register(info);
        for child in &self.children {
            child.register_into(tree, Some(id), next_id);
        }
    }
}
