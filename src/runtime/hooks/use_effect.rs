//! Side-effect hook entry point.

pub fn use_effect(effect: impl FnOnce() + 'static) {
    if let Some(context) = super::current_context() {
        context.queue_effect(Box::new(effect));
    } else {
        effect();
    }
}
