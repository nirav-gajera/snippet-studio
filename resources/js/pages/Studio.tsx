import { Head, Link } from '@inertiajs/react';
import { useEffect, useMemo, useState } from 'react';

type Preset = 'team' | 'tutorial';
type StageBackground = 'none' | 'aurora' | 'sunset' | 'ocean' | 'lavender' | 'paper';
type Settings = {
    background: string;
    stageBackground: StageBackground;
    padding: number;
    fontSize: number;
    lineNumbers: boolean;
    scale: number;
};
const presets: Record<Preset, Settings> = {
    team: {
        background: '#29253b',
        stageBackground: 'aurora',
        padding: 36,
        fontSize: 15,
        lineNumbers: false,
        scale: 2,
    },
    tutorial: {
        background: '#f1ede6',
        stageBackground: 'paper',
        padding: 52,
        fontSize: 16,
        lineNumbers: true,
        scale: 2,
    },
};
const stageBackgrounds: Record<StageBackground, { label: string; css: string }> = {
    none: { label: 'None', css: '#15141d' },
    aurora: { label: 'Aurora', css: 'linear-gradient(135deg, #34226f 0%, #8c3d7b 48%, #f09a67 100%)' },
    sunset: { label: 'Sunset', css: 'linear-gradient(135deg, #4b1d4d 0%, #d35d65 52%, #f5b36b 100%)' },
    ocean: { label: 'Ocean', css: 'linear-gradient(135deg, #102d4f 0%, #176b83 52%, #7ac9bc 100%)' },
    lavender: { label: 'Lavender', css: 'linear-gradient(135deg, #30245f 0%, #7763bd 52%, #d9a9d1 100%)' },
    paper: { label: 'Paper', css: 'linear-gradient(135deg, #e8dfd2 0%, #f6cdbb 52%, #d8c3e8 100%)' },
};
const starter = `pub async fn share(snippet: Snippet) -> Result<Image> {
    let formatted = format_code(&snippet.source)?;
    export_png(formatted, snippet.style).await
}`;

function isSettings(value: unknown): value is Settings {
    if (!value || typeof value !== 'object') return false;
    const settings = value as Partial<Settings>;
    return (
        typeof settings.background === 'string' &&
        typeof settings.stageBackground === 'string' &&
        ['none', 'aurora', 'sunset', 'ocean', 'lavender', 'paper'].includes(settings.stageBackground) &&
        typeof settings.padding === 'number' &&
        typeof settings.fontSize === 'number' &&
        typeof settings.lineNumbers === 'boolean' &&
        typeof settings.scale === 'number'
    );
}

export default function Studio() {
    const [code, setCode] = useState(starter),
        [title, setTitle] = useState('share.rs'),
        [language, setLanguage] = useState('Rust'),
        [preset, setPreset] = useState<Preset>('team'),
        [compare, setCompare] = useState(false),
        [settings, setSettings] = useState(presets.team),
        [compareSettings, setCompareSettings] = useState(presets.tutorial),
        [compareSide, setCompareSide] = useState<'left' | 'right'>('left'),
        [notice, setNotice] = useState('Ready'),
        [tab, setTab] = useState<'code' | 'preview' | 'style'>('code'),
        [formatPreview, setFormatPreview] = useState<string | null>(null);
    const lines = useMemo(() => code.split('\n'), [code]);
    const proposed = useMemo(
        () =>
            code
                .split('\n')
                .map((line) => line.trimEnd())
                .join('\n')
                .replace(/\{\s*\n/g, '{\n')
                .replace(/\n\s*\}/g, '\n}'),
        [code],
    );
    const choosePreset = (value: Preset) => {
        if (compare && compareSide === 'right') {
            setCompareSettings(presets[value]);
        } else {
            setPreset(value);
            setSettings(presets[value]);
        }
    };
    const selectedSettings = compare && compareSide === 'right' ? compareSettings : settings;
    const updateSelectedSettings = (next: Settings) => {
        if (compare && compareSide === 'right') setCompareSettings(next);
        else setSettings(next);
    };
    useEffect(() => {
        try {
            const raw = localStorage.getItem('snippet-studio-draft');
            if (!raw) return;
            const draft = JSON.parse(raw) as Partial<{
                code: string;
                title: string;
                language: string;
                preset: Preset;
                compare: boolean;
                settings: Settings;
                compareSettings: Settings;
                compareSide: 'left' | 'right';
            }>;
            if (typeof draft.code === 'string') setCode(draft.code);
            if (typeof draft.title === 'string') setTitle(draft.title);
            if (typeof draft.language === 'string') setLanguage(draft.language);
            if (draft.preset === 'team' || draft.preset === 'tutorial') setPreset(draft.preset);
            if (typeof draft.compare === 'boolean') setCompare(draft.compare);
            if (isSettings(draft.settings)) setSettings(draft.settings);
            if (isSettings(draft.compareSettings)) setCompareSettings(draft.compareSettings);
            if (draft.compareSide === 'left' || draft.compareSide === 'right') setCompareSide(draft.compareSide);
            setNotice('Draft restored from this browser');
        } catch {
            localStorage.removeItem('snippet-studio-draft');
            setNotice('Saved draft could not be restored');
        }
    }, []);
    const requestFormat = () => {
        if (proposed === code) {
            setNotice('Already formatted');
            return;
        }
        setFormatPreview(proposed);
        setNotice('Review the formatting preview');
    };
    const applyFormat = () => {
        if (formatPreview !== null) setCode(formatPreview);
        setFormatPreview(null);
        setNotice('Formatting applied in your browser');
    };
    const copyCode = async () => {
        try {
            await navigator.clipboard.writeText(code);
            setNotice('Code copied');
        } catch {
            const input = document.createElement('textarea');
            input.value = code;
            document.body.appendChild(input);
            input.select();
            document.execCommand('copy');
            input.remove();
            setNotice('Code copied');
        }
    };
    const _legacyDownload = () => {
        const canvas = document.createElement('canvas'),
            width = 920,
            lineHeight = settings.fontSize * 1.7,
            header = 54,
            footer = 30,
            height = Math.max(260, settings.padding * 2 + header + footer + lines.length * lineHeight);
        canvas.width = width * settings.scale;
        canvas.height = height * settings.scale;
        const ctx = canvas.getContext('2d');
        if (!ctx) return;
        ctx.scale(settings.scale, settings.scale);
        ctx.fillStyle = settings.background;
        ctx.fillRect(0, 0, width, height);
        ctx.fillStyle = settings.background === '#f1ede6' ? '#5935cf' : '#beaaFF';
        ctx.font = '700 13px system-ui';
        ctx.fillText(title, settings.padding, settings.padding + 17);
        ctx.font = `${settings.fontSize}px ui-monospace, monospace`;
        ctx.fillStyle = settings.background === '#f1ede6' ? '#26232d' : '#f5f2ff';
        lines.forEach((line, i) =>
            ctx.fillText(
                `${settings.lineNumbers ? `${String(i + 1).padStart(2, '0')}  ` : ''}${line}`,
                settings.padding,
                settings.padding + header + i * lineHeight,
            ),
        );
        ctx.font = '10px system-ui';
        ctx.fillStyle = settings.background === '#f1ede6' ? '#7c7485' : '#a9a1bb';
        ctx.fillText('snippet studio', settings.padding, height - settings.padding / 2);
        const link = document.createElement('a');
        link.download = `${title.replace(/\.[^.]+$/, '')}.png`;
        link.href = canvas.toDataURL('image/png');
        link.click();
        setNotice(`PNG downloaded · ${canvas.width} × ${canvas.height}px`);
    };
    const _downloadForeignObject = async () => {
        const preview = document.querySelector<HTMLElement>('.stage .preview-art');
        if (!preview) {
            setNotice('Preview is not ready to export');
            return;
        }
        const rect = preview.getBoundingClientRect();
        const clone = cloneWithComputedStyles(preview);
        const svg = `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xhtml="http://www.w3.org/1999/xhtml" width="${rect.width}" height="${rect.height}"><foreignObject width="100%" height="100%"><xhtml:div xmlns="http://www.w3.org/1999/xhtml" style="width:${rect.width}px;height:${rect.height}px">${clone.outerHTML}</xhtml:div></foreignObject></svg>`;
        const image = new Image();
        const url = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));
        image.onload = () => {
            const canvas = document.createElement('canvas');
            canvas.width = Math.round(rect.width * settings.scale);
            canvas.height = Math.round(rect.height * settings.scale);
            const context = canvas.getContext('2d');
            if (!context) return;
            context.scale(settings.scale, settings.scale);
            context.drawImage(image, 0, 0, rect.width, rect.height);
            URL.revokeObjectURL(url);
            const link = document.createElement('a');
            link.download = `${title.replace(/\.[^.]+$/, '')}.png`;
            link.href = canvas.toDataURL('image/png');
            link.click();
            setNotice(`PNG downloaded · ${canvas.width} × ${canvas.height}px`);
        };
        image.onerror = () => {
            URL.revokeObjectURL(url);
            setNotice('PNG export failed; try again');
        };
        image.src = url;
    };

    const download = () => {
        const previews = document.querySelectorAll<HTMLElement>('.stage .preview-art');
        const preview = previews[compare && compareSide === 'right' ? 1 : 0];
        if (!preview) {
            setNotice('Preview is not ready to export');
            return;
        }

        const exportSettings = selectedSettings;
        const rect = preview.getBoundingClientRect();
        const cardHeight = Math.max(rect.height, requiredCardHeight(rect.width, exportSettings, lines));
        const backgroundPadding = exportSettings.stageBackground === 'none' ? 0 : 72;
        const exportWidth = rect.width + backgroundPadding * 2;
        const exportHeight = cardHeight + backgroundPadding * 2;
        const canvas = document.createElement('canvas');
        canvas.width = Math.round(exportWidth * exportSettings.scale);
        canvas.height = Math.round(exportHeight * exportSettings.scale);
        const context = canvas.getContext('2d');
        if (!context) {
            setNotice('PNG export is not available in this browser');
            return;
        }

        context.scale(exportSettings.scale, exportSettings.scale);
        if (exportSettings.stageBackground !== 'none') {
            drawStageBackground(context, exportWidth, exportHeight, exportSettings.stageBackground);
        }
        drawPreviewCard(
            context,
            rect.width,
            cardHeight,
            exportSettings,
            title,
            lines,
            language,
            backgroundPadding,
            backgroundPadding,
        );

        const link = document.createElement('a');
        link.download = `${title.replace(/\.[^.]+$/, '')}.png`;
        link.href = canvas.toDataURL('image/png');
        link.click();
        setNotice(`PNG downloaded · ${canvas.width} × ${canvas.height}px`);
    };

    return (
        <>
            <Head title="Snippet Studio" />
            <div className="studio-shell">
                <header className="studio-topbar">
                    <Link href="/" className="brand">
                        <span className="brand-mark">S</span> snippet studio
                    </Link>
                    <div className="studio-actions">
                        <button className="icon-button" aria-label="Toggle appearance">
                            ◐
                        </button>
                        <button
                            className="button button-quiet"
                            onClick={() => {
                                localStorage.setItem(
                                    'snippet-studio-draft',
                                    JSON.stringify({
                                        code,
                                        title,
                                        language,
                                        preset,
                                        compare,
                                        settings,
                                        compareSettings,
                                        compareSide,
                                    }),
                                );
                                setNotice('Draft saved in this browser');
                            }}
                        >
                            Save draft
                        </button>
                        <button className="button button-primary" onClick={download}>
                            Export PNG <span>↗</span>
                        </button>
                    </div>
                </header>
                <div className="studio-tabs">
                    <button className={tab === 'code' ? 'active' : ''} onClick={() => setTab('code')}>
                        01 Code
                    </button>
                    <button className={tab === 'preview' ? 'active' : ''} onClick={() => setTab('preview')}>
                        02 Preview
                    </button>
                    <button className={tab === 'style' ? 'active' : ''} onClick={() => setTab('style')}>
                        03 Style
                    </button>
                </div>
                <main className="studio-layout">
                    <aside className={`source-panel panel ${tab !== 'code' ? 'mobile-hidden' : ''}`}>
                        <div className="panel-heading">
                            <span>Source</span>
                            <span className="status-dot">● Live</span>
                        </div>
                        <div className="source-controls">
                            <select value={language} onChange={(e) => setLanguage(e.target.value)}>
                                {['TypeScript', 'JavaScript', 'JSON', 'SQL', 'Rust', 'PHP', 'Plain text'].map((x) => (
                                    <option key={x}>{x}</option>
                                ))}
                            </select>
                            <button onClick={requestFormat}>Format</button>
                        </div>
                        <textarea
                            value={code}
                            onChange={(e) => setCode(e.target.value.slice(0, 30000))}
                            spellCheck={false}
                            aria-label="Source code"
                        />
                        {formatPreview !== null && (
                            <div className="format-review">
                                <strong>Formatting preview</strong>
                                <pre>{formatPreview}</pre>
                                <div>
                                    <button className="button button-primary" onClick={applyFormat}>
                                        Apply
                                    </button>
                                    <button
                                        className="button button-outline"
                                        onClick={() => {
                                            setFormatPreview(null);
                                            setNotice('Formatting cancelled');
                                        }}
                                    >
                                        Cancel
                                    </button>
                                </div>
                            </div>
                        )}
                        <div className="cleanup">
                            <small>Paste cleanup</small>
                            <label>
                                <input type="checkbox" /> Markdown fences
                            </label>
                            <label>
                                <input type="checkbox" /> Copied line numbers
                            </label>
                        </div>
                        <button className="text-link clear-button" onClick={() => setCode('')}>
                            Clear source
                        </button>
                    </aside>
                    <section className={`stage-panel ${tab === 'code' ? 'mobile-hidden' : ''}`}>
                        <div className="stage-toolbar">
                            <div>
                                <button className={!compare ? 'selected' : ''} onClick={() => setCompare(false)}>
                                    Single
                                </button>
                                <button className={compare ? 'selected' : ''} onClick={() => setCompare(true)}>
                                    Compare
                                </button>
                            </div>
                            <span>
                                {Math.round(920 * settings.scale)} ×{' '}
                                {Math.round(
                                    Math.max(260, settings.padding * 2 + 84 + lines.length * settings.fontSize * 1.7) *
                                        settings.scale,
                                )}
                                px
                            </span>
                            <div>
                                <button>Fit</button>
                                <button>100%</button>
                            </div>
                        </div>
                        <div
                            className={`stage ${compare ? 'compare-stage' : ''}`}
                            style={
                                selectedSettings.stageBackground === 'none'
                                    ? undefined
                                    : {
                                          backgroundImage: stageBackgrounds[selectedSettings.stageBackground].css,
                                          backgroundSize: 'cover',
                                      }
                            }
                        >
                            <PreviewFrame title={title} settings={settings} lines={lines} language={language} />
                            {compare && (
                                <PreviewFrame
                                    title={title}
                                    settings={compareSettings}
                                    lines={lines}
                                    language={language}
                                />
                            )}
                        </div>
                        <div className="template-drawer">
                            <span>Templates</span>
                            <button className={preset === 'team' ? 'chosen' : ''} onClick={() => choosePreset('team')}>
                                Team Chat
                            </button>
                            <button
                                className={preset === 'tutorial' ? 'chosen' : ''}
                                onClick={() => choosePreset('tutorial')}
                            >
                                Tutorial
                            </button>
                        </div>
                    </section>
                    <aside className={`inspector panel ${tab !== 'style' ? 'mobile-hidden' : ''}`}>
                        <span className="inspector-status">{notice}</span>
                        <div className="panel-heading">
                            <span>Presentation</span>
                            {/* <span>×</span> */}
                        </div>
                        <div className="inspector-section">
                            <small>Preset</small>
                            <div className="preset-list">
                                <button
                                    className={preset === 'team' ? 'selected' : ''}
                                    onClick={() => choosePreset('team')}
                                >
                                    Team Chat <span>↗</span>
                                </button>
                                <button
                                    className={preset === 'tutorial' ? 'selected' : ''}
                                    onClick={() => choosePreset('tutorial')}
                                >
                                    Tutorial <span>↗</span>
                                </button>
                            </div>
                            {compare && (
                                <div className="compare-target">
                                    <small>Editing comparison</small>
                                    <div className="preset-list">
                                        <button
                                            className={compareSide === 'left' ? 'selected' : ''}
                                            onClick={() => setCompareSide('left')}
                                        >
                                            Left card <span>1</span>
                                        </button>
                                        <button
                                            className={compareSide === 'right' ? 'selected' : ''}
                                            onClick={() => setCompareSide('right')}
                                        >
                                            Right card <span>2</span>
                                        </button>
                                    </div>
                                </div>
                            )}
                        </div>
                        <div className="inspector-section">
                            <small>Canvas</small>
                            <label>
                                Filename
                                <input
                                    className="inspector-text"
                                    value={title}
                                    onChange={(e) => setTitle(e.target.value)}
                                />
                            </label>
                            {/* <span className="inspector-status">{notice}</span> */}
                            <label>
                                Background{' '}
                                <input
                                    type="color"
                                    value={selectedSettings.background}
                                    onChange={(e) =>
                                        updateSelectedSettings({
                                            ...selectedSettings,
                                            background: e.target.value,
                                        })
                                    }
                                />
                            </label>
                            <label>
                                Artwork background
                                <select
                                    value={selectedSettings.stageBackground}
                                    onChange={(e) =>
                                        updateSelectedSettings({
                                            ...selectedSettings,
                                            stageBackground: e.target.value as StageBackground,
                                        })
                                    }
                                >
                                    {Object.entries(stageBackgrounds).map(([value, option]) => (
                                        <option key={value} value={value}>
                                            {option.label}
                                        </option>
                                    ))}
                                </select>
                            </label>
                            <label>
                                Padding{' '}
                                <input
                                    type="range"
                                    min="20"
                                    max="80"
                                    value={selectedSettings.padding}
                                    onChange={(e) =>
                                        updateSelectedSettings({
                                            ...selectedSettings,
                                            padding: Number(e.target.value),
                                        })
                                    }
                                />
                            </label>
                            <label>
                                Output scale{' '}
                                <select
                                    value={selectedSettings.scale}
                                    onChange={(e) =>
                                        updateSelectedSettings({
                                            ...selectedSettings,
                                            scale: Number(e.target.value),
                                        })
                                    }
                                >
                                    <option value="1">1×</option>
                                    <option value="2">2× Retina</option>
                                    <option value="3">3×</option>
                                </select>
                            </label>
                        </div>
                        <div className="inspector-section">
                            <small>Code</small>
                            <label>
                                Font size{' '}
                                <input
                                    type="range"
                                    min="12"
                                    max="22"
                                    value={selectedSettings.fontSize}
                                    onChange={(e) =>
                                        updateSelectedSettings({
                                            ...selectedSettings,
                                            fontSize: Number(e.target.value),
                                        })
                                    }
                                />
                            </label>
                            <label>
                                Line numbers{' '}
                                <input
                                    type="checkbox"
                                    checked={selectedSettings.lineNumbers}
                                    onChange={(e) =>
                                        updateSelectedSettings({
                                            ...selectedSettings,
                                            lineNumbers: e.target.checked,
                                        })
                                    }
                                />
                            </label>
                        </div>
                        <div className="export-summary">
                            <small>Actions</small>
                            <button className="button button-primary" onClick={download}>
                                Download PNG <span>↓</span>
                            </button>
                            <button className="button button-outline" onClick={copyCode}>
                                Copy code
                            </button>
                        </div>
                    </aside>
                </main>
                <div className="mobile-export">
                    <button onClick={download} className="button button-primary">
                        Export PNG <span>↗</span>
                    </button>
                </div>
            </div>
        </>
    );
}

function Preview({
    title,
    settings,
    lines,
    language,
}: {
    title: string;
    settings: Settings;
    lines: string[];
    language: string;
}) {
    return (
        <div
            className="preview-art"
            style={{
                background: settings.background,
                padding: settings.padding,
            }}
        >
            <div className="preview-header">
                <span className="window-dots">
                    <i />
                    <i />
                    <i />
                </span>
                <span>{title}</span>
                <span>⋯</span>
            </div>
            <pre
                style={{
                    fontSize: settings.fontSize,
                    color: settings.background === '#f1ede6' ? '#26232d' : '#f5f2ff',
                }}
            >
                {lines.map((line, i) => (
                    <code key={i} className="preview-line">
                        <span className="line-number">
                            {settings.lineNumbers ? String(i + 1).padStart(2, '0') : ''}
                        </span>
                        <span>
                            <Highlighted line={line} language={language} light={settings.background === '#f1ede6'} />
                        </span>
                    </code>
                ))}
            </pre>
            <div className="preview-footer">
                <span>snippet studio</span>
                <span>{language.toLowerCase()}</span>
            </div>
        </div>
    );
}

function PreviewFrame({
    title,
    settings,
    lines,
    language,
}: {
    title: string;
    settings: Settings;
    lines: string[];
    language: string;
}) {
    return (
        <div className="preview-frame">
            <Preview title={title} settings={settings} lines={lines} language={language} />
        </div>
    );
}
type SyntaxKind = 'plain' | 'comment' | 'string' | 'number' | 'keyword' | 'type' | 'function';
type SyntaxToken = { text: string; kind: SyntaxKind };
type SyntaxPalette = Record<SyntaxKind, string>;

const keywordSets: Record<string, Set<string>> = {
    javascript: new Set(
        'const let var function return export import from async await if else for while new class extends try catch throw'.split(
            ' ',
        ),
    ),
    typescript: new Set(
        'const let var function return export import from async await if else for while new class extends interface type public private readonly implements as satisfies'.split(
            ' ',
        ),
    ),
    json: new Set(['true', 'false', 'null']),
    sql: new Set(
        'select from where and or insert into values update set delete create table alter join left right inner outer on as group by order having limit distinct'.split(
            ' ',
        ),
    ),
    rust: new Set(
        'fn pub mod use struct enum impl trait let mut const static async await move ref self Self return if else match loop while for in where crate super as'.split(
            ' ',
        ),
    ),
    php: new Set(
        'function return class public private protected static new echo namespace use if else foreach as try catch throw extends implements'.split(
            ' ',
        ),
    ),
};

const typeSets: Record<string, Set<string>> = {
    javascript: new Set('String Number Boolean Object Array Promise Error'.split(' ')),
    typescript: new Set('string number boolean unknown never void any Record Array Promise'.split(' ')),
    sql: new Set('integer varchar text boolean date timestamp numeric'.split(' ')),
    rust: new Set('String str bool i8 i16 i32 i64 u8 u16 u32 u64 usize isize Result Option Vec'.split(' ')),
    php: new Set('string int float bool array mixed null callable'.split(' ')),
};

function languageKey(language: string) {
    return language.toLowerCase().replace('script', 'script');
}

function syntaxPalette(language: string, light: boolean): SyntaxPalette {
    const palettes: Record<string, [string, string, string]> = {
        javascript: ['#c586c0', '#ce9178', '#6a9955'],
        typescript: ['#569cd6', '#ce9178', '#6a9955'],
        json: ['#d19a66', '#98c379', '#7f848e'],
        sql: ['#c678dd', '#98c379', '#7f848e'],
        rust: ['#ff9d5c', '#a8d6a1', '#8d8798'],
        php: ['#c586c0', '#ce9178', '#6a9955'],
        'plain text': ['#5935cf', '#577f55', '#7c7485'],
    };
    const [keyword, string, comment] = palettes[languageKey(language)] ?? palettes['plain text'];
    return {
        plain: light ? '#26232d' : '#f5f2ff',
        keyword: light ? keyword : keyword,
        string,
        comment,
        number: light ? '#986c2e' : '#d19a66',
        type: light ? '#176b83' : '#7ac9bc',
        function: light ? '#5935cf' : '#beaaFF',
    };
}

function tokenizeLine(line: string, language: string): SyntaxToken[] {
    if (language === 'Plain text') return [{ text: line, kind: 'plain' }];
    const key = languageKey(language);
    const keywords = keywordSets[key] ?? new Set<string>();
    const types = typeSets[key] ?? new Set<string>();
    const tokens: SyntaxToken[] = [];
    const pattern = /\/\/.*|--.*|#.*|`[^`]*`|'[^']*'|"[^"]*"|\b\d+(?:\.\d+)?\b|\b[A-Za-z_$][\w$]*\b/g;
    let cursor = 0;
    for (const match of line.matchAll(pattern)) {
        const index = match.index ?? cursor;
        if (index > cursor) tokens.push({ text: line.slice(cursor, index), kind: 'plain' });
        const text = match[0];
        const lower = text.toLowerCase();
        const kind: SyntaxKind = /^(\/\/|--|#)/.test(text)
            ? 'comment'
            : /^['"`]/.test(text)
              ? 'string'
              : /^\d/.test(text)
                ? 'number'
                : keywords.has(language === 'SQL' ? lower : text)
                  ? 'keyword'
                  : types.has(language === 'SQL' ? lower : text)
                    ? 'type'
                    : /\s*\(/.test(line.slice(index + text.length))
                      ? 'function'
                      : 'plain';
        tokens.push({ text, kind });
        cursor = index + text.length;
    }
    if (cursor < line.length) tokens.push({ text: line.slice(cursor), kind: 'plain' });
    return tokens.length ? tokens : [{ text: '', kind: 'plain' }];
}

function wrapCanvasLine(context: CanvasRenderingContext2D, line: string, maxWidth: number, font: string): string[] {
    context.font = font;
    if (!line) return [''];
    const units = line.match(/\s+|[^\s()[\]{}.,;:+\-*/=<>]+|[()[\]{}.,;:+\-*/=<>]/g) ?? [line];
    const wrapped: string[] = [];
    let current = '';
    for (const unit of units) {
        if (current && context.measureText(current + unit).width > maxWidth) {
            wrapped.push(current);
            current = unit.trimStart();
        } else {
            current += unit;
        }
        if (context.measureText(current).width > maxWidth) {
            let remainder = current;
            current = '';
            while (remainder.length) {
                let split = remainder.length;
                while (split > 1 && context.measureText(remainder.slice(0, split)).width > maxWidth) split -= 1;
                wrapped.push(remainder.slice(0, split));
                remainder = remainder.slice(split).trimStart();
            }
        }
    }
    if (current || !wrapped.length) wrapped.push(current);
    return wrapped;
}

function requiredCardHeight(width: number, settings: Settings, lines: string[]): number {
    const canvas = document.createElement('canvas');
    const context = canvas.getContext('2d');
    if (!context) return 0;
    const padding = settings.padding;
    const lineHeight = settings.fontSize * 1.7;
    const codeStart = padding + 42 + 28 + settings.fontSize;
    const codeX = padding + (settings.lineNumbers ? 38 : 0);
    const maxCodeWidth = Math.max(80, width - padding - codeX);
    const font = `${settings.fontSize}px SFMono-Regular, Consolas, monospace`;
    const wrappedCount = lines.reduce(
        (count, line) => count + wrapCanvasLine(context, line, maxCodeWidth, font).length,
        0,
    );
    return codeStart + Math.max(wrappedCount - 1, 0) * lineHeight + 55;
}

function Highlighted({ line, language, light }: { line: string; language: string; light: boolean }) {
    const palette = syntaxPalette(language, light);
    return (
        <>
            {tokenizeLine(line, language).map((token, i) => {
                return (
                    <span style={{ color: palette[token.kind] }} key={`${language}-${i}`}>
                        {token.text}
                    </span>
                );
            })}
        </>
    );
}

function drawPreviewCard(
    context: CanvasRenderingContext2D,
    width: number,
    height: number,
    settings: Settings,
    title: string,
    lines: string[],
    language: string,
    offsetX = 0,
    offsetY = 0,
) {
    const light = settings.background === '#f1ede6';
    const ink = light ? '#26232d' : '#f5f2ff';
    const muted = light ? '#7c7485' : '#a9a1bb';
    const padding = settings.padding;
    const headerHeight = 42;
    const lineHeight = settings.fontSize * 1.7;
    const codeStart = padding + headerHeight + 28 + settings.fontSize;
    const codeX = padding + (settings.lineNumbers ? 38 : 0);
    const maxCodeWidth = Math.max(80, width - padding - codeX);
    const font = `${settings.fontSize}px SFMono-Regular, Consolas, monospace`;
    const wrappedLines = lines.flatMap((line, index) =>
        wrapCanvasLine(context, line, maxCodeWidth, font).map((text, segment) => ({
            text,
            number: segment === 0 ? index + 1 : null,
        })),
    );
    const footerTop = codeStart + Math.max(wrappedLines.length - 1, 0) * lineHeight + 25;

    context.save();
    context.translate(offsetX, offsetY);
    context.beginPath();
    context.roundRect(0, 0, width, height, 12);
    context.clip();
    context.fillStyle = settings.background;
    context.fillRect(0, 0, width, height);

    context.strokeStyle = light ? '#dedce5' : '#ffffff13';
    context.lineWidth = 1;
    context.beginPath();
    context.moveTo(padding, padding + headerHeight);
    context.lineTo(width - padding, padding + headerHeight);
    context.stroke();

    const dots = ['#f48375', '#f2bd6f', '#87c78b'];
    dots.forEach((color, index) => {
        context.fillStyle = color;
        context.beginPath();
        context.arc(padding + 21 + index * 12, padding + 21, 3.5, 0, Math.PI * 2);
        context.fill();
    });

    context.fillStyle = muted;
    context.font = '11px SFMono-Regular, Consolas, monospace';
    context.textAlign = 'center';
    context.fillText(title, width / 2, padding + 25);
    context.textAlign = 'right';
    context.fillText('⋯', width - padding - 18, padding + 25);
    context.textAlign = 'left';

    wrappedLines.forEach((wrappedLine, index) => {
        const y = codeStart + index * lineHeight;
        context.font = font;
        if (settings.lineNumbers && wrappedLine.number !== null) {
            context.fillStyle = muted;
            context.fillText(String(wrappedLine.number).padStart(2, '0'), padding, y);
        }
        drawHighlightedCanvasLine(context, wrappedLine.text, codeX, y, settings.fontSize, ink, light, language);
    });

    context.strokeStyle = light ? '#dedce5' : '#ffffff13';
    context.beginPath();
    context.moveTo(padding - 1, footerTop);
    context.lineTo(width - padding + 1, footerTop);
    context.stroke();
    context.fillStyle = muted;
    context.font = '10px system-ui, sans-serif';
    context.fillText('snippet studio', padding, footerTop + 20);
    context.textAlign = 'right';
    context.fillText(language.toLowerCase(), width - padding, footerTop + 20);
    context.textAlign = 'left';
    context.restore();
}

function drawStageBackground(
    context: CanvasRenderingContext2D,
    width: number,
    height: number,
    background: StageBackground,
) {
    const colors: Record<Exclude<StageBackground, 'none'>, [string, string, string]> = {
        aurora: ['#34226f', '#8c3d7b', '#f09a67'],
        sunset: ['#4b1d4d', '#d35d65', '#f5b36b'],
        ocean: ['#102d4f', '#176b83', '#7ac9bc'],
        lavender: ['#30245f', '#7763bd', '#d9a9d1'],
        paper: ['#e8dfd2', '#f6cdbb', '#d8c3e8'],
    };
    if (background === 'none') return;
    const gradient = context.createLinearGradient(0, 0, width, height);
    const [start, middle, end] = colors[background];
    gradient.addColorStop(0, start);
    gradient.addColorStop(0.52, middle);
    gradient.addColorStop(1, end);
    context.fillStyle = gradient;
    context.fillRect(0, 0, width, height);

    const glow = context.createRadialGradient(
        width * 0.18,
        height * 0.12,
        0,
        width * 0.18,
        height * 0.12,
        Math.max(width, height) * 0.7,
    );
    glow.addColorStop(0, '#ffffff28');
    glow.addColorStop(1, '#ffffff00');
    context.fillStyle = glow;
    context.fillRect(0, 0, width, height);
}

function drawHighlightedCanvasLine(
    context: CanvasRenderingContext2D,
    line: string,
    x: number,
    y: number,
    fontSize: number,
    ink: string,
    light: boolean,
    language: string,
) {
    const palette = syntaxPalette(language, light);
    let cursor = x;
    for (const token of tokenizeLine(line, language)) {
        context.fillStyle = palette[token.kind] ?? ink;
        context.font = `${fontSize}px SFMono-Regular, Consolas, monospace`;
        context.fillText(token.text || ' ', cursor, y);
        cursor += context.measureText(token.text).width;
    }
}

function cloneWithComputedStyles(element: HTMLElement): HTMLElement {
    const clone = element.cloneNode(true) as HTMLElement;
    const sourceNodes = [element, ...Array.from(element.querySelectorAll<HTMLElement>('*'))];
    const cloneNodes = [clone, ...Array.from(clone.querySelectorAll<HTMLElement>('*'))];
    sourceNodes.forEach((source, index) => {
        const target = cloneNodes[index];
        if (!target) return;
        const computed = getComputedStyle(source);
        target.setAttribute(
            'style',
            Array.from(computed)
                .map((property) => `${property}:${computed.getPropertyValue(property)};`)
                .join(''),
        );
    });
    return clone;
}
