//! Mounting a virtual node tree into a browser element.

use wasm_bindgen::JsValue;

use std::cell::RefCell;
use std::rc::Rc;

use crate::runtime::hooks::{HookContext, with_hook_context};
use crate::runtime::node::{IntoNode, Node, NodeRef};
use crate::runtime::patch::{Live, adopt, reconcile};

pub fn mount(selector: &str, app: impl IntoNode) -> Result<(), JsValue> {
    let document = crate::runtime::dom::document()?;
    let root = document
        .query_selector(selector)?
        .ok_or_else(|| JsValue::from_str("mount target was not found"))?;
    let rendered = crate::runtime::dom::render_node(&app.into_node())?;
    root.set_inner_html("");
    root.append_child(&rendered)?;
    Ok(())
}

/// What is on screen: the rendered tree and the node refs pointing into it.
#[derive(Default)]
struct Tree {
    children: Vec<Live>,
    node_refs: Vec<NodeRef>,
}

pub struct MountedApp {
    root: web_sys::Element,
    _hooks: Rc<HookContext>,
    tree: Rc<RefCell<Tree>>,
}

impl MountedApp {
    pub fn unmount(self) {}
}

impl Drop for MountedApp {
    fn drop(&mut self) {
        // Effects are undone while the DOM they may refer to still exists.
        self._hooks.run_cleanups();
        // Clear the DOM before dropping the listeners (`blur` may fire).
        self.root.set_inner_html("");
        if let Ok(mut tree) = self.tree.try_borrow_mut() {
            tree.children.clear();
            for node_ref in tree.node_refs.drain(..) {
                *node_ref.borrow_mut() = None;
            }
        }
    }
}

/// Render a component into the element matching `selector`, replacing what it
/// contains, and keep it up to date.
pub fn mount_component<F>(selector: &str, render: F) -> Result<MountedApp, JsValue>
where
    F: Fn() -> Node + 'static,
{
    start(selector, render, false)
}

/// Like [`mount_component`], but take over the HTML already inside the element
/// (see [`hydrate`](crate::runtime::hydrate)) instead of replacing it.
pub fn hydrate_component<F>(selector: &str, render: F) -> Result<MountedApp, JsValue>
where
    F: Fn() -> Node + 'static,
{
    start(selector, render, true)
}

fn start<F>(selector: &str, render: F, hydrating: bool) -> Result<MountedApp, JsValue>
where
    F: Fn() -> Node + 'static,
{
    let document = crate::runtime::dom::document()?;
    let root = document
        .query_selector(selector)?
        .ok_or_else(|| JsValue::from_str("mount target was not found"))?;
    let hooks = Rc::new(HookContext::default());
    let tree = Rc::new(RefCell::new(Tree::default()));
    let render: Rc<dyn Fn() -> Node> = Rc::new(render);
    let weak_hooks = Rc::downgrade(&hooks);
    let update_root = root.clone();
    let update_render = render.clone();
    let update_tree = tree.clone();
    hooks.set_update(Rc::new(move || {
        if let Some(hooks) = weak_hooks.upgrade() {
            if let Err(error) =
                render_into(&update_root, &hooks, &update_render, &update_tree, false)
            {
                web_sys::console::error_1(&error);
            }
        }
    }));
    if !hydrating {
        // Whatever the page showed before the first render is replaced.
        root.set_inner_html("");
    }
    render_into(&root, &hooks, &render, &tree, hydrating)?;
    Ok(MountedApp {
        root,
        _hooks: hooks,
        tree,
    })
}

fn render_into(
    root: &web_sys::Element,
    hooks: &Rc<HookContext>,
    render: &Rc<dyn Fn() -> Node>,
    tree: &Rc<RefCell<Tree>>,
    hydrating: bool,
) -> Result<(), JsValue> {
    let node = with_hook_context(hooks.clone(), || render());
    let document = crate::runtime::dom::document()?;
    {
        // A DOM event fired by the update itself must not start a second
        // one on top of it; state changes arrive through the scheduler.
        let Ok(mut tree) = tree.try_borrow_mut() else {
            return Err(JsValue::from_str("render called while rendering"));
        };
        let children = std::slice::from_ref(&node);
        if hydrating {
            tree.children = adopt(&document, root, children)?;
        } else {
            reconcile(&document, root, &mut tree.children, children)?;
        }
        let mut refs = Vec::new();
        for child in &tree.children {
            child.node_refs(&mut refs);
        }
        for old in tree.node_refs.drain(..) {
            *old.borrow_mut() = None;
        }
        for (node_ref, element) in refs {
            *node_ref.borrow_mut() = Some(element);
            tree.node_refs.push(node_ref);
        }
    }
    hooks.flush_effects();
    Ok(())
}
