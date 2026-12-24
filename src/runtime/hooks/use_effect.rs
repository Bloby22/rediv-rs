//! Side-effect hooks.

use std::rc::Rc;

use super::Cleanup;

/// Run `effect` after every render that reaches this call.
pub fn use_effect(effect: impl FnOnce() + 'static) {
    if let Some(context) = super::current_context() {
        context.queue_effect(Box::new(effect));
    } else {
        effect();
    }
}

/// Run `effect` after the first render and again whenever `deps` change.
///
/// The closure it returns is the cleanup: it runs before the next run of the
/// effect and when the component is unmounted. Return `|| ()` when there is
/// nothing to clean up. Pass `()` as `deps` to run once.
///
/// Outside a component the effect runs at once and its cleanup is never
/// called.
pub fn use_effect_with<D, C>(deps: D, effect: impl FnOnce(&D) -> C + 'static)
where
    D: PartialEq + 'static,
    C: FnOnce() + 'static,
{
    let Some(context) = super::current_context() else {
        effect(&deps);
        return;
    };
    let (slot, _) = context.state(|| (None::<Rc<D>>, context.new_cleanup()));
    let mut slot = slot.borrow_mut();
    if slot.0.as_deref() == Some(&deps) {
        return;
    }
    let deps = Rc::new(deps);
    slot.0 = Some(deps.clone());
    let cleanup: Cleanup = slot.1.clone();
    context.queue_effect(Box::new(move || {
        let previous = cleanup.borrow_mut().take();
        if let Some(previous) = previous {
            previous();
        }
        let next = effect(&deps);
        *cleanup.borrow_mut() = Some(Box::new(next));
    }));
}
