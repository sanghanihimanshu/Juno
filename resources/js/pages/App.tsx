import { Head, Link, useForm } from '@inertiajs/react';
import BrandLockup from '../components/BrandLockup';

interface Props {
    name: string;
    email: string;
    setup_pending: boolean;
    setup_url: string | null;
}

export default function App({ name, email, setup_pending, setup_url }: Props) {
    const logout = useForm({});

    return (
        <main className="app-shell">
            <Head title="Workspace · Juno" />
            <header className="app-header">
                <BrandLockup className="brand-lockup" />
                <button type="button" onClick={() => logout.post('/logout')} disabled={logout.processing}>
                    {logout.processing ? 'Signing out…' : 'Sign out'}
                </button>
            </header>
            <section className="app-placeholder">
                {setup_pending ? (
                    <>
                        <span>SETUP INCOMPLETE</span>
                        <h1>Finish setting up Juno, {name}.</h1>
                        <p>
                            {setup_url
                                ? 'Your workspace stays private until you review and apply its initial blueprint.'
                                : `The initial setup is still in progress. Ask the instance administrator to continue. Signed in as ${email}.`}
                        </p>
                        {setup_url && (
                            <Link className="button-primary" href={setup_url}>
                                Continue setup
                            </Link>
                        )}
                    </>
                ) : (
                    <>
                        <span>WORKSPACE READY</span>
                        <h1>Your Juno instance is ready, {name}.</h1>
                        <p>{email} · Your organization setup is complete on this installation.</p>
                    </>
                )}
            </section>
        </main>
    );
}
