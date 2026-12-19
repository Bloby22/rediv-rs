use rediv::prelude::*;

#[component]
pub fn render_counter() -> Element {
    let count = use_state(|| 0_u32);
    let increment = count.clone();
    let decrement = count.clone();
    let reset = count.clone();

    <main class="counter">
        <p class="eyebrow">Rediv example</p>
        <h1>Counter</h1>
        <output aria-live="polite" aria-label="Current count">
            {count.get()}
        </output>
        <div class="controls">
            <button
                type="button"
                aria-label="Decrease count"
                onclick={move |_| decrement.update(|value| *value = value.saturating_sub(1))}
            >
                −
            </button>
            <button
                type="button"
                class="primary"
                onclick={move |_| increment.update(|value| *value += 1)}
            >
                Add one
            </button>
            <button type="button" onclick={move |_| reset.set(0)}>
                Reset
            </button>
        </div>
        <p class="hint">State persists between renders.</p>
    </main>
}
