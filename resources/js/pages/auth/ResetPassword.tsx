import type { FormEvent } from 'react';
import { Link, useForm } from '@inertiajs/react';
import AuthFrame from '../../components/AuthFrame';

interface Props {
    token: string;
    email: string;
}

export default function ResetPassword({ token, email }: Props) {
    const form = useForm({
        token,
        email,
        password: '',
        password_confirmation: '',
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/reset-password');
    }

    return (
        <AuthFrame
            title="Choose a new password"
            storyTitle="Back to your work."
            storyCopy="Choose a new password to restore access to your organization’s Juno workspace."
        >
            <div className="auth-heading">
                <p className="eyebrow">ACCOUNT RECOVERY</p>
                <h1>Choose a new password.</h1>
                <p>Use at least 12 characters and avoid passwords you use elsewhere.</p>
            </div>
            <form className="auth-form" onSubmit={submit}>
                <div className="form-field">
                    <label htmlFor="reset_email">Email address</label>
                    <input id="reset_email" type="email" value={email} readOnly autoComplete="username" />
                </div>
                <div className="form-field">
                    <label htmlFor="reset_password">New password</label>
                    <input
                        id="reset_password"
                        type="password"
                        required
                        minLength={12}
                        autoComplete="new-password"
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                        aria-invalid={Boolean(form.errors.password)}
                        aria-describedby={form.errors.password ? 'reset_password_error' : 'reset_password_help'}
                    />
                    {form.errors.password ? (
                        <span id="reset_password_error" className="field-error" role="alert">
                            {form.errors.password}
                        </span>
                    ) : (
                        <span id="reset_password_help" className="field-help">
                            Use 12 or more characters.
                        </span>
                    )}
                </div>
                <div className="form-field">
                    <label htmlFor="reset_password_confirmation">Confirm password</label>
                    <input
                        id="reset_password_confirmation"
                        type="password"
                        required
                        minLength={12}
                        autoComplete="new-password"
                        value={form.data.password_confirmation}
                        onChange={(event) => form.setData('password_confirmation', event.target.value)}
                        aria-invalid={Boolean(form.errors.password_confirmation)}
                        aria-describedby={
                            form.errors.password_confirmation ? 'reset_password_confirmation_error' : undefined
                        }
                    />
                    {form.errors.password_confirmation && (
                        <span id="reset_password_confirmation_error" className="field-error" role="alert">
                            {form.errors.password_confirmation}
                        </span>
                    )}
                </div>
                <button className="button-primary" type="submit" disabled={form.processing}>
                    {form.processing ? 'Updating…' : 'Update password'}
                </button>
            </form>
            <Link className="auth-back-link" href="/login">
                Back to sign in
            </Link>
        </AuthFrame>
    );
}
