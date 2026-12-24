//! Cached computation hook.

/// Return the result of `compute`, running it again only when `deps` change.
pub fn use_memo<D, T>(deps: D, compute: impl FnOnce(&D) -> T) -> T
where
    D: PartialEq + 'static,
    T: Clone + 'static,
{
    let Some(context) = super::current_context() else {
        return compute(&deps);
    };
    let (slot, _) = context.state(|| None::<(D, T)>);
    if let Some((previous, value)) = slot.borrow().as_ref() {
        if *previous == deps {
            return value.clone();
        }
    }
    let value = compute(&deps);
    *slot.borrow_mut() = Some((deps, value.clone()));
    value
}
