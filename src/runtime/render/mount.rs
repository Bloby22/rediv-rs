//! Mounting a virtual node tree into a browser element.

use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use web_sys::Event;

use std::cell::RefCell;
use std::rc::Rc;

use crate::runtime::hooks::{HookContext, with_hook_context};
use crate::runtime::node::{IntoNode, Node, NodeRef};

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

pub struct MountedApp {
    root: web_sys::Element,
    _hooks: Rc<HookContext>,
    listeners: Rc<RefCell<Vec<Closure<dyn FnMut(Event)>>>>,
    node_refs: Rc<RefCell<Vec<NodeRef>>>,
}

impl MountedApp {
    pub fn unmount(self) {}
}

impl Drop for MountedApp {
    fn drop(&mut self) {
        self.root.set_inner_html("");
        self.listeners.borrow_mut().clear();
        for node_ref in self.node_refs.borrow_mut().drain(..) {
            *node_ref.borrow_mut() = None;
        }
    }
}

pub fn mount_component<F>(selector: &str, render: F) -> Result<MountedApp, JsValue>
where
    F: Fn() -> Node + 'static,
{
    let document = crate::runtime::dom::document()?;
    let root = document
        .query_selector(selector)?
        .ok_or_else(|| JsValue::from_str("mount target was not found"))?;
    let hooks = Rc::new(HookContext::default());
    let listeners = Rc::new(RefCell::new(Vec::new()));
    let node_refs = Rc::new(RefCell::new(Vec::new()));
    let render: Rc<dyn Fn() -> Node> = Rc::new(render);
    let weak_hooks = Rc::downgrade(&hooks);
    let update_root = root.clone();
    let update_render = render.clone();
    let update_listeners = listeners.clone();
    let update_node_refs = node_refs.clone();
    hooks.set_update(Rc::new(move || {
        if let Some(hooks) = weak_hooks.upgrade() {
            if let Err(error) = render_into(
                &update_root,
                &hooks,
                &update_render,
                &update_listeners,
                &update_node_refs,
            ) {
                web_sys::console::error_1(&error);
            }
        }
    }));
    render_into(&root, &hooks, &render, &listeners, &node_refs)?;
    Ok(MountedApp {
        root,
        _hooks: hooks,
        listeners,
        node_refs,
    })
}

fn render_into(
    root: &web_sys::Element,
    hooks: &Rc<HookContext>,
    render: &Rc<dyn Fn() -> Node>,
    listeners: &Rc<RefCell<Vec<Closure<dyn FnMut(Event)>>>>,
    node_refs: &Rc<RefCell<Vec<NodeRef>>>,
) -> Result<(), JsValue> {
    let node = with_hook_context(hooks.clone(), || render());
    let mut next_listeners = Vec::new();
    let mut next_node_refs = Vec::new();
    let rendered =
        crate::runtime::dom::render_node_with(&node, &mut next_listeners, &mut next_node_refs)?;
    for node_ref in node_refs.borrow_mut().drain(..) {
        if !next_node_refs
            .iter()
            .any(|next_ref| std::rc::Rc::ptr_eq(next_ref, &node_ref))
        {
            *node_ref.borrow_mut() = None;
        }
    }
    root.set_inner_html("");
    root.append_child(&rendered)?;
    *listeners.borrow_mut() = next_listeners;
    *node_refs.borrow_mut() = next_node_refs;
    hooks.flush_effects();
    Ok(())
}
