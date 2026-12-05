import type { FormEvent } from 'react';
import { Link, useForm } from '@inertiajs/react';
import SetupFrame from '../../components/SetupFrame';

interface Props {
    available: boolean;
    key_generated: boolean;
}

export default function Admin({ available, key_generated }: Props) {
    const form = useForm({
        setup_key: '',
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/setup/admin');
    }

    const contextItems = [
        { label: 'Access', value: 'First administrator' },
        { label: 'Public sign-up', value: 'Disabled' },
    ];

    return (
        <SetupFrame
            step={1}
            kicker="First run · access"
            title={available ? 'Create the first administrator.' : 'This instance is already claimed.'}
            description={
                available
                    ? 'Create the owner account for this Juno installation. No account is needed before this step.'
                    : 'Initial setup is closed. Sign in with an existing administrator account to continue.'
            }
            contextTitle="One owner account. Your installation."
            contextDescription="Bootstrap access is single-use and is permanently closed after the first administrator is created."
            contextItems={contextItems}
        >
            {!available ? (
                <div className="setup-form">
                    <div className="callout" role="status">
                        The one-time setup route is no longer available for this instance.
                    </div>
                    <Link className="button-primary" href="/login">
                        Go to sign in
                    </Link>
                </div>
            ) : !key_generated ? (
                <div className="setup-form">
                    <div className="callout" role="status">
                        <strong>Waiting for the instance operator.</strong>
                        <span>
                            Ask them to run <code>juno:setup-key</code> on this server. The one-time key is shared
                            through a trusted channel.
                        </span>
                    </div>
                    <p className="field-help">
                        No public sign-up is available. The setup key is stored as a hash and invalidated after use.
                    </p>
                </div>
            ) : (
                <form className="setup-form" onSubmit={submit}>
                    <div className="form-grid">
                        <div className="form-field full">
                            <label htmlFor="setup_key">One-time setup key</label>
                            <input
                                id="setup_key"
                                type="password"
                                autoComplete="off"
                                value={form.data.setup_key}
                                onChange={(event) => form.setData('setup_key', event.target.value)}
                                aria-invalid={Boolean(form.errors.setup_key)}
                                aria-describedby={
                                    form.errors.setup_key ? 'setup_key_error setup_key_help' : 'setup_key_help'
                                }
                            />
                            {form.errors.setup_key ? (
                                <>
                                    <span id="setup_key_error" className="field-error" role="alert">
                                        {form.errors.setup_key}
                                    </span>
                                    <span id="setup_key_help" className="field-help">
                                        Ask the operator for the latest key. Generating a replacement invalidates
                                        earlier keys.
                                    </span>
                                </>
                            ) : (
                                <span id="setup_key_help" className="field-help">
                                    Use the latest key provided by the operator of this installation. Reissuing a key
                                    invalidates earlier ones.
                                </span>
                            )}
                        </div>
                        <div className="form-field full">
                            <label htmlFor="admin_name">Your name</label>
                            <input
                                id="admin_name"
                                autoComplete="name"
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                aria-invalid={Boolean(form.errors.name)}
                                aria-describedby={form.errors.name ? 'admin_name_error' : undefined}
                            />
                            {form.errors.name && (
                                <span id="admin_name_error" className="field-error" role="alert">
                                    {form.errors.name}
                                </span>
                            )}
                        </div>
                        <div className="form-field full">
                            <label htmlFor="admin_email">Work email</label>
                            <input
                                id="admin_email"
                                type="email"
                                autoComplete="email"
                                value={form.data.email}
                                onChange={(event) => form.setData('email', event.target.value)}
                                aria-invalid={Boolean(form.errors.email)}
                                aria-describedby={form.errors.email ? 'admin_email_error' : undefined}
                            />
                            {form.errors.email && (
                                <span id="admin_email_error" className="field-error" role="alert">
                                    {form.errors.email}
                                </span>
                            )}
                        </div>
                        <div className="form-field">
                            <label htmlFor="admin_password">Password</label>
                            <input
                                id="admin_password"
                                type="password"
                                autoComplete="new-password"
                                minLength={12}
                                value={form.data.password}
                                onChange={(event) => form.setData('password', event.target.value)}
                                aria-invalid={Boolean(form.errors.password)}
                                aria-describedby={form.errors.password ? 'admin_password_error' : 'admin_password_help'}
                            />
                            {form.errors.password ? (
                                <span id="admin_password_error" className="field-error" role="alert">
                                    {form.errors.password}
                                </span>
                            ) : (
                                <span id="admin_password_help" className="field-help">
                                    Use at least 12 characters.
                                </span>
                            )}
                        </div>
                        <div className="form-field">
                            <label htmlFor="admin_password_confirmation">Confirm password</label>
                            <input
                                id="admin_password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                minLength={12}
                                value={form.data.password_confirmation}
                                onChange={(event) => form.setData('password_confirmation', event.target.value)}
                                aria-invalid={Boolean(form.errors.password_confirmation)}
                                aria-describedby={
                                    form.errors.password_confirmation ? 'admin_password_confirmation_error' : undefined
                                }
                            />
                            {form.errors.password_confirmation && (
                                <span id="admin_password_confirmation_error" className="field-error" role="alert">
                                    {form.errors.password_confirmation}
                                </span>
                            )}
                        </div>
                    </div>
                    <button className="button-primary" type="submit" disabled={form.processing}>
                        {form.processing ? 'Creating administrator…' : 'Create administrator'}
                    </button>
                </form>
            )}
        </SetupFrame>
    );
}
