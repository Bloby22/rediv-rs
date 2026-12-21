use rediv_sdk::prelude::*;

use crate::content::{credits_for, Credit, Service, SERVICES, SPOTIFY_URL};

fn icon(data: icons::IconData, size: u32) -> Element {
    icons::icon(data, icons::IconProps::new().size(size))
}

fn waveform() -> Element {
    let heights = [
        34, 58, 82, 46, 96, 64, 38, 74, 100, 52, 88, 42, 68, 92, 56, 78, 36, 84, 62, 48, 98, 70,
        44, 80, 54, 90, 40, 66, 86, 50, 76, 60,
    ];
    let bars: Vec<Element> = heights
        .iter()
        .enumerate()
        .map(|(index, height)| {
            el("span")
                .class("eq-bar")
                .style("height", format!("{height}%"))
                .style("animation-delay", format!("{}ms", index * 70))
                .build()
        })
        .collect();
    el("div")
        .class("waveform")
        .attr("aria-hidden", "true")
        .child(bars)
        .build()
}

fn credit_card(credit: &Credit) -> Element {
    let stat = credit
        .stat
        .map(|stat| el("span").class("stat-chip").child(stat).build());
    el("article")
        .class("card credit-card")
        .key(crate::content::credit_id(credit))
        .child(
            el("div")
                .class("flex items-center justify-between gap-3")
                .child(
                    el("span")
                        .class("platform-chip")
                        .child(icon(icons::icons::CIRCLE_PLAY, 16))
                        .child(credit.platform_label)
                        .build(),
                )
                .child(stat)
                .build(),
        )
        .child(el("h3").child(credit.name).build())
        .child(el("p").child(credit.role).build())
        .child(
            el("a")
                .class("card-link")
                .attr("href", credit.url)
                .attr("target", "_blank")
                .attr("rel", "noreferrer")
                .child("Open")
                .child(icon(icons::icons::ARROW_UP_RIGHT, 18))
                .build(),
        )
        .build()
}

fn service_card(service: &Service, data: icons::IconData) -> Element {
    el("article")
        .class("card service-card")
        .child(
            el("div")
                .class("icon-badge")
                .child(icon(data, 26))
                .build(),
        )
        .child(el("h3").child(service.title).build())
        .child(el("p").child(service.text).build())
        .build()
}

fn service_cards() -> Vec<Element> {
    let data = [
        icons::icons::SLIDERS_HORIZONTAL,
        icons::icons::AUDIO_WAVEFORM,
        icons::icons::HEADPHONES,
    ];
    SERVICES
        .iter()
        .zip(data)
        .map(|(service, data)| service_card(service, data))
        .collect()
}

#[component]
pub fn render_vj_scut() -> Element {
    let filter = use_state(|| "all".to_owned());
    let all = filter.clone();
    let spotify = filter.clone();
    let youtube = filter.clone();
    let current = filter.get();
    let credits: Vec<Element> = credits_for(&current).into_iter().map(credit_card).collect();

    <main class="page">
        <nav class="nav flex items-center justify-between gap-4">
            <a class="logo" href="#top">{icon(icons::icons::AUDIO_WAVEFORM, 22)} VJ SCUT</a>
            <div class="nav-links flex items-center gap-4">
                <a href="#work">Work</a>
                <a href="#services">Services</a>
                <a href="#about">About</a>
                <a class="nav-cta" href={SPOTIFY_URL} target="_blank" rel="noreferrer">Spotify</a>
            </div>
        </nav>

        <header class="hero" id="top">
            <p class="eyebrow flex items-center gap-3">{icon(icons::icons::MAP_PIN, 16)} Brno, Czech Republic — Audio Engineering</p>
            <h1><span>VJ</span> <span class="outline">SCUT</span></h1>
            <p class="lead">Audio engineer specializing in mixing and mastering. Formerly active as a music producer, now focused entirely on audio engineering — clean, loud and built to translate.</p>
            <div class="hero-actions flex flex-wrap gap-3">
                <a class="btn btn-primary" href={SPOTIFY_URL} target="_blank" rel="noreferrer">{icon(icons::icons::PLAY, 18)} Listen on Spotify</a>
                <a class="btn btn-ghost" href="#work">Selected work</a>
            </div>
            {waveform()}
            <div class="hero-stats flex flex-wrap gap-4">
                <span><strong>Mixing</strong> stems to record</span>
                <span><strong>Mastering</strong> streaming-ready</span>
                <span><strong>Brno, CZ</strong> working worldwide</span>
            </div>
        </header>

        <div class="marquee" aria-hidden="true">
            <div class="marquee-track">
                <span>Mixing ✦ Mastering ✦ Audio Engineering ✦ VJ Scut ✦ Brno ✦ </span>
                <span>Mixing ✦ Mastering ✦ Audio Engineering ✦ VJ Scut ✦ Brno ✦ </span>
            </div>
        </div>

        <section class="section" id="work">
            <div class="section-head flex items-center justify-between flex-wrap gap-4">
                <div>
                    <p class="eyebrow">Selected work</p>
                    <h2>Credits</h2>
                </div>
                <div class="filters flex gap-3" role="group" aria-label="Filter credits by platform">
                    <button type="button" class={if current == "all" { "filter is-active" } else { "filter" }} onclick={move |_| all.set("all".to_owned())}>All</button>
                    <button type="button" class={if current == "spotify" { "filter is-active" } else { "filter" }} onclick={move |_| spotify.set("spotify".to_owned())}>Spotify</button>
                    <button type="button" class={if current == "youtube" { "filter is-active" } else { "filter" }} onclick={move |_| youtube.set("youtube".to_owned())}>YouTube</button>
                </div>
            </div>
            <div class="grid credits">{credits}</div>
        </section>

        <section class="section" id="services">
            <p class="eyebrow">Services</p>
            <h2>What I do</h2>
            <div class="grid">{service_cards()}</div>
            <ol class="process grid">
                <li><span>01</span><strong>Send the stems</strong><p>Your track, references and the sound you are after.</p></li>
                <li><span>02</span><strong>Mix</strong><p>Balance, space and punch, checked on more than one system.</p></li>
                <li><span>03</span><strong>Master</strong><p>Loud and clear, ready for every streaming platform.</p></li>
                <li><span>04</span><strong>Delivery</strong><p>Final files with the credit: Mix and Master by VJ Scut.</p></li>
            </ol>
        </section>

        <section class="section about" id="about">
            <p class="eyebrow">About</p>
            <h2>Producer ear. Engineer mindset.</h2>
            <div class="grid about-grid">
                <article class="card">
                    <div class="icon-badge">{icon(icons::icons::DISC_3, 26)}</div>
                    <h3>VJ Scut</h3>
                    <p>VJ Scut is an audio engineer from Brno, Czech Republic, specializing in mixing and mastering. Formerly active as a music producer, he has since shifted his focus entirely to mixing and mastering, dedicating his work to audio engineering.</p>
                </article>
                <article class="card">
                    <div class="icon-badge">{icon(icons::icons::CODE, 26)}</div>
                    <h3>BlobyCZ</h3>
                    <p>He also operates under the pseudonym BlobyCZ, where he works as a programmer and software developer. This very page is built in Rust with his own Rediv SDK crates.</p>
                </article>
            </div>
        </section>

        <footer class="footer">
            <h2>Let’s make it hit harder.</h2>
            <a class="btn btn-primary" href={SPOTIFY_URL} target="_blank" rel="noreferrer">{icon(icons::icons::PLAY, 18)} VJ Scut on Spotify</a>
            <p class="footer-note">VJ Scut — mixing and mastering, Brno, Czech Republic. Built with Rediv SDK crates: runtime, lucide-rediv, rediv-ui, rediv-tailwind, rediv-animation.</p>
        </footer>
    </main>
}
