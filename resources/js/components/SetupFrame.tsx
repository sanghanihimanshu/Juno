import type { ReactNode } from 'react';
import { Head } from '@inertiajs/react';
import BrandLockup from './BrandLockup';

const steps = ['Administrator', 'Organization', 'Blueprint', 'Review'];

interface ContextItem {
    label: string;
    value: string;
}

interface Props {
    step: number;
    title: string;
    kicker: string;
    description: string;
    contextTitle: string;
    contextDescription: string;
    contextItems?: ContextItem[];
    modules?: string[];
    children: ReactNode;
}

export default function SetupFrame({
    step,
    title,
    kicker,
    description,
    contextTitle,
    contextDescription,
    contextItems = [],
    modules = [],
    children,
}: Props) {
    return (
        <>
            <Head title={`${title} · Juno`} />
            <main className="setup-shell">
                <div className="setup-identity">
                    <BrandLockup className="brand-lockup" />
                    <span className="local-badge">
                        <span className="status-dot" />
                        Private to this installation
                    </span>
                </div>

                <section className="setup-progress" aria-label="Setup progress">
                    <div className="progress-caption">
                        <span>
                            First run · step {step} of {steps.length}
                        </span>
                        <span>{Math.round((step / steps.length) * 100)}% complete</span>
                    </div>
                    <ol className="progress-steps">
                        {steps.map((label, index) => {
                            const stepNumber = index + 1;
                            const state = stepNumber === step ? 'current' : stepNumber < step ? 'complete' : '';
                            return (
                                <li
                                    className={state}
                                    key={label}
                                    aria-current={stepNumber === step ? 'step' : undefined}
                                >
                                    <span className="progress-bar" />
                                    <span className="progress-label">{label}</span>
                                </li>
                            );
                        })}
                    </ol>
                </section>

                <div className="setup-frame">
                    <section className="setup-main">
                        <p className="eyebrow">{kicker}</p>
                        <h1>{title}</h1>
                        <p className="page-description">{description}</p>
                        {children}
                    </section>

                    <aside className="setup-context" aria-label="Juno installation preview">
                        <div className="context-kicker">
                            <span className="status-dot" />
                            YOUR JUNO INSTANCE
                        </div>
                        <div className="context-intro">
                            <h2>{contextTitle}</h2>
                            <p>{contextDescription}</p>
                        </div>

                        <div className="instance-preview">
                            <div className="preview-heading">
                                <span>LOCAL WORKSPACE</span>
                                <span className="preview-ready">
                                    <i /> SETUP
                                </span>
                            </div>
                            <dl className="preview-details">
                                {contextItems.map(({ label, value }) => (
                                    <div key={label}>
                                        <dt>{label}</dt>
                                        <dd>{value}</dd>
                                    </div>
                                ))}
                            </dl>
                            {modules.length > 0 && (
                                <div className="preview-capabilities">
                                    <span>PROPOSED MODULES</span>
                                    <ul>
                                        {modules.map((module) => (
                                            <li key={module}>{module}</li>
                                        ))}
                                    </ul>
                                </div>
                            )}
                        </div>
                        <p className="context-footnote">Your records stay on the server that runs Juno.</p>
                    </aside>
                </div>

                <p className="setup-footer">
                    Juno BMT <span>·</span> Self-hosted business, your way
                </p>
            </main>
        </>
    );
}
