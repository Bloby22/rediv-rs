use rediv_sdk::prelude::*;

#[component]
pub fn render_portfolio() -> Element {
    let filter = use_state(|| "all".to_owned());
    let all = filter.clone();
    let code = filter.clone();
    let music = filter.clone();
    let current = filter.get();
    let show_code = current == "all" || current == "code";
    let show_music = current == "all" || current == "music";

    <main class="page">
        <header class="hero">
            <p class="eyebrow">Brno · Full Backend Developer · VJ SCUT</p>
            <h1>Michal</h1>
            <p class="lead">Programátor a mix master. Stavím backend, vlastní nástroje a SDK v Rustu — a míchám horrorcore a underground rap.</p>
            <nav class="links" aria-label="Odkazy">
                <a href="https://github.com/Bloby22">GitHub @Bloby22</a>
                <a href="https://github.com/rediv-rs/rediv-rs">Rediv SDK</a>
                <a href="https://open.spotify.com/track/7qoSjzhyz65NseBwEOKOi5">Bass na Spotify</a>
            </nav>
        </header>

        <section class="filters" aria-label="Filtr projektů">
            <button type="button" onclick={move |_| all.set("all".to_owned())}>Všechno</button>
            <button type="button" onclick={move |_| code.set("code".to_owned())}>Kód</button>
            <button type="button" onclick={move |_| music.set("music".to_owned())}>Hudba</button>
            <span class="current">{current}</span>
        </section>

        <section class="grid">
            {(show_code).then(|| el("article").class("card").child(el("h2").child("Rediv SDK").build()).child(el("p").child("Full SDK pro web a desktop v Rustu: runtime, UI, router, state, form, fetch, 2 199 Lucide ikon, Tailwind, PostCSS, Sass, animace, testing a devtools.").build()).child(el("a").attr("href", "https://github.com/rediv-rs/rediv-rs").child("Otevřít repozitář").build()).build())}
            {(show_code).then(|| el("article").class("card").child(el("h2").child("Open source").build()).child(el("p").child("Mergnuté příspěvky do fiber, redis-py, cargo-machete, koa a libuv.").build()).build())}
            {(show_code).then(|| el("article").class("card").child(el("h2").child("SwippOS · 4HENrs · P45Theme").build()).child(el("p").child("Vlastní OS skeleton, PS4 homebrew toolkit v Rustu a PS5-inspirované téma pro PS4 v C a C++.").build()).build())}
            {(show_music).then(|| el("article").class("card").child(el("h2").child("VJ SCUT").build()).child(el("p").child("Mix a master. Track Bass je live na Spotify. Kredit: Mix and Master by VJ SCUT.").build()).child(el("a").attr("href", "https://open.spotify.com/track/7qoSjzhyz65NseBwEOKOi5").child("Poslechnout Bass").build()).build())}
        </section>

        <section class="skills">
            <h2>Co umím</h2>
            <ul>
                <li>Rust, Go, Python, C a C++</li>
                <li>Backend, API, CLI nástroje a SDK</li>
                <li>Mix, master a horrorcore texty</li>
            </ul>
        </section>

        <footer>
            <p>Postaveno s Rediv SDK — jedna závislost, feature flagy, .rsx šablony.</p>
            <p>{slugify("Michal — Full Backend Developer")}</p>
        </footer>
    </main>
}
