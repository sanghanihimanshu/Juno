import type { ReactNode } from 'react';
import { Head, usePage } from '@inertiajs/react';
import BrandLockup from './BrandLockup';

interface Props {
    title: string;
    storyTitle: string;
    storyCopy: string;
    children: ReactNode;
}

export default function AuthFrame({ title, storyTitle, storyCopy, children }: Props) {
    const status = usePage().props.status;

    return (
        <>
            <Head title={`${title} · Juno`} />
            <main className="auth-shell">
                <section className="auth-frame" aria-label="Juno account access">
                    <aside className="auth-story">
                        <BrandLockup className="brand-lockup" />
                        <div className="auth-story-content">
                            <p className="auth-story-label">YOUR INSTANCE · YOUR TERMS</p>
                            <div className="auth-seal" aria-hidden="true">
                                <img src="/juno-mark.svg" alt="" />
                            </div>
                            <h2>{storyTitle}</h2>
                            <p>{storyCopy}</p>
                        </div>
                        <div className="auth-story-footer">
                            <span className="status-dot" />
                            <span>PRIVATE INSTANCE</span>
                            <span aria-hidden="true">·</span>
                            <span>OPERATOR-MANAGED</span>
                        </div>
                    </aside>
                    <div className="auth-panel">
                        {typeof status === 'string' && (
                            <div className="auth-status" role="status">
                                {status}
                            </div>
                        )}
                        {children}
                        <p className="auth-footnote">Access is managed by this Juno instance.</p>
                    </div>
                </section>
            </main>
        </>
    );
}
