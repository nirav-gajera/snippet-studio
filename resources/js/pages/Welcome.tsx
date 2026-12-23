import { Head, Link } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

const rustSample = `pub async fn share(snippet: Snippet) -> Result<Image> {
    let formatted = format_code(&snippet.source)?;
    export_png(formatted, snippet.style).await
}`;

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
                        <Link href="/studio">Studio</Link>
                        <a href="#how-it-works">How it works</a>
                        <a href="#templates">Templates</a>
                    </nav>
                    <div className="top-actions">
                        <Link className="button button-primary" href="/studio">
                            Open Studio <span>↗</span>
                        </Link>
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
                                <Link className="button button-primary button-large" href="/studio">
                                    Open Studio <span>↗</span>
                                </Link>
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
                                <Link href="/studio" className="text-link">
                                    Try the formatter <span>↗</span>
                                </Link>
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
                                <Link href="/studio" className="text-link light">
                                    Compare presets <span>↗</span>
                                </Link>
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
                            <Link href="/studio" className="button button-primary mt-2">
                                Open the workspace <span>↗</span>
                            </Link>
                        </div>
                    </section>
                </main>
                <footer className="footer wrap">
                    <span className="brand">
                        <span className="brand-mark">S</span> snippet studio
                    </span>
                    <span>Public workspace · No sign in required</span>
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
                <code>{code}</code>
            </pre>
            <div className="art-footer">
                <span>snippet studio</span>
                <span>rust</span>
            </div>
        </div>
    );
}
