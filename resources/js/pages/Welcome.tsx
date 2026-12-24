import { Head, Link } from '@inertiajs/react';
import { useEffect, useRef, useState, type MouseEvent, type ReactNode } from 'react';

const rustSample = `pub async fn share(snippet: Snippet) -> Result<Image> {
    let formatted = format_code(&snippet.source)?;
    let artwork = render_artwork(formatted, snippet.style)?;
    let image = export_png(artwork).await?;
    notify_ready(&snippet.title).await?;
    Ok(image)
}

async fn notify_ready(title: &str) -> Result<()> {
    tracing::info!(snippet = title, "snippet export ready");
    Ok(())
}`;

function openStudio(event: MouseEvent<HTMLAnchorElement>) {
    event.preventDefault();
    window.location.assign('/studio');
}

export default function Welcome() {
    const [heroRef, heroVisible] = useScrollReveal<HTMLElement>();
    const [stepsRef, stepsVisible] = useScrollReveal<HTMLElement>();
    const [storyRef, storyVisible] = useScrollReveal<HTMLElement>();
    const [calloutRef, calloutVisible] = useScrollReveal<HTMLElement>();

    return (
        <>
            <Head title="Snippet Studio - Make your code worth sharing" />
            <div className="site-shell">
                <header className="topbar public-topbar">
                    <Link href="/" className="brand">
                        <span className="brand-mark">S</span> snippet studio
                    </Link>
                    <nav>
                        <a href="/studio" onClick={openStudio}>
                            Studio
                        </a>
                        <a href="#how-it-works">How it works</a>
                        <a href="#templates">Templates</a>
                    </nav>
                    <div className="top-actions">
                        <a className="button button-primary" href="/studio" onClick={openStudio}>
                            Open Studio <span>↗</span>
                        </a>
                    </div>
                </header>
                <main>
                    <section ref={heroRef} className={`hero wrap reveal ${heroVisible ? 'is-visible' : ''}`}>
                        <div className="hero-copy">
                            <p className="eyebrow">A calmer way to share code</p>
                            <h1>
                                Make your code
                                <br />
                                <em>worth sharing.</em>
                            </h1>
                            <p className="hero-lede">
                                Paste a snippet, format it, style it for the right audience, and export the whole
                                artwork as a crisp PNG.
                            </p>
                            <div className="hero-actions">
                                <a className="button button-primary button-large" href="/studio" onClick={openStudio}>
                                    Open Studio <span>↗</span>
                                </a>
                                <a className="text-link" href="#how-it-works">
                                    See how it works <span>↓</span>
                                </a>
                            </div>
                            <div className="trust-note">No account required · Your code stays in your browser</div>
                        </div>
                        <div className="hero-art">
                            <LandingArtwork code={rustSample} title="share.rs" />
                        </div>
                    </section>
                    <section
                        ref={stepsRef}
                        id="how-it-works"
                        className={`template-strip wrap reveal ${stepsVisible ? 'is-visible' : ''}`}
                    >
                        <div>
                            <p className="eyebrow">A focused workspace</p>
                            <h2>
                                From source to share
                                <br />
                                in a few thoughtful steps.
                            </h2>
                        </div>
                        <div className="template-pills">
                            <span className="pill active">Paste</span>
                            <span className="pill">Style</span>
                            <span className="pill">Export</span>
                        </div>
                    </section>
                    <section ref={storyRef} className={`story wrap reveal ${storyVisible ? 'is-visible' : ''}`}>
                        <div className="story-card warm">
                            <div>
                                <p className="eyebrow">01 / Make it clear</p>
                                <h2>
                                    Format with
                                    <br />a second look.
                                </h2>
                                <p>
                                    Preview a browser-side formatting change before applying it. Keep your original
                                    source safe and your code readable.
                                </p>
                                <a href="/studio" className="text-link" onClick={openStudio}>
                                    Try the formatter <span>↗</span>
                                </a>
                            </div>
                            <div className="diff-card">
                                <small>REVIEW BEFORE APPLY</small>
                                <code>
                                    <del>let result=run(input);</del>
                                    <br />
                                    <span>let result = run(input);</span>
                                    <br />
                                    <span>
                                        println!("{'{'}result:?{'}'}");
                                    </span>
                                </code>
                            </div>
                        </div>
                        <div id="templates" className="story-card dark">
                            <div>
                                <p className="eyebrow">02 / Find your frame</p>
                                <h2>
                                    One snippet,
                                    <br />
                                    two perspectives.
                                </h2>
                                <p>
                                    Compare Team Chat and Tutorial presets on one stage, then export the presentation
                                    that fits the moment.
                                </p>
                                <a href="/studio" className="text-link light" onClick={openStudio}>
                                    Compare presets <span>↗</span>
                                </a>
                            </div>
                            <div className="mini-art">
                                <LandingArtwork
                                    code={`const frame = {
    title: "ship it",
    theme: "aurora",
    padding: 48,
};

function renderSnippet(source, frame) {
    return exportImage({ source, ...frame });
}

renderSnippet(code, frame);`}
                                    title="frame.js"
                                    compact
                                />
                            </div>
                        </div>
                    </section>
                    <section
                        ref={calloutRef}
                        className={`library-callout wrap reveal ${calloutVisible ? 'is-visible' : ''}`}
                    >
                        <div>
                            <p className="eyebrow">Built for developers</p>
                            <h2>
                                Good code deserves
                                <br />a good frame.
                            </h2>
                        </div>
                        <div>
                            <p>
                                Use the live preview to tune background, padding, type size, line numbers, and output
                                scale. Export the exact artwork card you can see.
                            </p>
                            <a href="/studio" className="button button-primary mt-2" onClick={openStudio}>
                                Open the workspace <span>↗</span>
                            </a>
                        </div>
                    </section>
                </main>
                <footer className="footer wrap">
                    <span className="brand">
                        <span className="brand-mark">S</span> snippet studio
                    </span>
                    <span className="footer-links">
                        <span>Public workspace · No sign in required ·</span>
                        <a
                            href="https://niravgajera.indevs.in/"
                            target="_blank"
                            rel="noreferrer"
                            title="Developer Profile"
                        >
                            Nirav Gajera &nbsp;&nbsp;&nbsp;|
                        </a>
                        <a
                            className="github-link"
                            href="https://github.com/nirav-gajera/snippet-studio"
                            target="_blank"
                            rel="noreferrer"
                            aria-label="Snippet Studio on GitHub"
                            title="Snippet Studio Github repo"
                        >
                            <svg viewBox="0 0 24 24" aria-hidden="true" focusable="false">
                                <path d="M12 .7a12 12 0 0 0-3.8 23.4c.6.1.8-.3.8-.6v-2.2c-3.3.7-4-1.4-4-1.4-.5-1.3-1.3-1.6-1.3-1.6-1.1-.8.1-.8.1-.8 1.2.1 1.8 1.2 1.8 1.2 1.1 1.8 2.8 1.3 3.5 1 .1-.8.4-1.3.8-1.6-2.7-.3-5.6-1.4-5.6-6.1 0-1.3.5-2.4 1.2-3.3-.1-.3-.5-1.6.1-3.3 0 0 1-.3 3.3 1.2a11.4 11.4 0 0 1 6 0c2.3-1.5 3.3-1.2 3.3-1.2.6 1.7.2 3 .1 3.3.8.9 1.2 2 1.2 3.3 0 4.7-2.9 5.8-5.6 6.1.4.4.8 1.1.8 2.2v3.3c0 .3.2.7.8.6A12 12 0 0 0 12 .7Z" />
                            </svg>
                        </a>
                    </span>
                </footer>
            </div>
        </>
    );
}

function useScrollReveal<T extends HTMLElement>() {
    const ref = useRef<T>(null);
    const [visible, setVisible] = useState(false);

    useEffect(() => {
        const element = ref.current;
        if (!element) return;
        if (!('IntersectionObserver' in window)) {
            setVisible(true);
            return;
        }
        const observer = new IntersectionObserver(
            ([entry]) => {
                if (entry.isIntersecting) {
                    setVisible(true);
                    observer.unobserve(element);
                }
            },
            { threshold: 0.12, rootMargin: '0px 0px -40px' },
        );
        observer.observe(element);
        return () => observer.disconnect();
    }, []);

    return [ref, visible] as const;
}

function LandingArtwork({ code, title, compact = false }: { code: string; title: string; compact?: boolean }) {
    const language = languageForTitle(title);

    return (
        <div className={`artwork ${compact ? 'compact' : ''}`}>
            <div className="window-bar">
                <span className="window-dots">
                    <i />
                    <i />
                    <i />
                </span>
                <span>{title}</span>
                <b>•••</b>
            </div>
            <pre>
                <code>{highlightLandingCode(code, language)}</code>
            </pre>
            <div className="art-footer">
                <span>snippet studio</span>
                <span>{language}</span>
            </div>
        </div>
    );
}

type LandingLanguage = 'rust' | 'javascript';

const landingKeywords: Record<LandingLanguage, Set<string>> = {
    rust: new Set('pub async fn let mut Result Ok impl struct enum match use mod trait return'.split(' ')),
    javascript: new Set('const let function return async await import export new true false null typeof'.split(' ')),
};

function languageForTitle(title: string): LandingLanguage {
    return title.toLowerCase().endsWith('.rs') ? 'rust' : 'javascript';
}

function highlightLandingCode(code: string, language: LandingLanguage): ReactNode[] {
    const tokenPattern =
        /(\s+|\/\/.*|\/\*[\s\S]*?\*\/|`(?:\\.|[^`])*`|"(?:\\.|[^"])*"|'(?:\\.|[^'])*'|[A-Za-z_$][\w$]*|\d+(?:\.\d+)?|[^\s])/g;
    return Array.from(code.matchAll(tokenPattern), ([token], index) => {
        const color = landingTokenColor(token, language);
        return (
            <span key={`${language}-${index}`} style={{ color }}>
                {token}
            </span>
        );
    });
}

function landingTokenColor(token: string, language: LandingLanguage): string {
    if (/^\s+$/.test(token)) return 'inherit';
    if (/^(\/\/|\/\*|`|"|')/.test(token)) return language === 'rust' ? '#c3e88d' : '#c3e88d';
    if (/^\d/.test(token)) return '#f78c6c';
    if (landingKeywords[language].has(token)) return language === 'rust' ? '#c792ea' : '#ff79c6';
    if (/^[A-Z][A-Za-z0-9_$]*$/.test(token)) return '#82aaff';
    if (/^[A-Za-z_$][\w$]*$/.test(token)) return language === 'rust' ? '#89ddff' : '#82aaff';
    return 'inherit';
}
