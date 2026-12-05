import type { FormEvent } from 'react';
import { Link, useForm } from '@inertiajs/react';
import AuthFrame from '../../components/AuthFrame';

export default function ForgotPassword() {
    const form = useForm({ email: '' });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/forgot-password');
    }

    return (
        <AuthFrame
            title="Password recovery"
            storyTitle="A secure way back in."
            storyCopy="Reset links are single-use and only sent to addresses belonging to existing members."
        >
            <div className="auth-heading">
                <p className="eyebrow">ACCOUNT RECOVERY</p>
                <h1>Forgot your password?</h1>
                <p>
                    Enter your member email. If delivery is enabled and an account matches, this instance will send a
                    one-time link. Otherwise, contact your Juno administrator.
                </p>
            </div>
            <form className="auth-form" onSubmit={submit}>
                <div className="form-field">
                    <label htmlFor="recovery_email">Email address</label>
                    <input
                        id="recovery_email"
                        type="email"
                        required
                        autoComplete="email"
                        autoCapitalize="none"
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                        aria-invalid={Boolean(form.errors.email)}
                        aria-describedby={form.errors.email ? 'recovery_email_error' : undefined}
                    />
                    {form.errors.email && (
                        <span id="recovery_email_error" className="field-error" role="alert">
                            {form.errors.email}
                        </span>
                    )}
                    <span className="field-help">For privacy, we don’t confirm whether an account exists.</span>
                </div>
                <button className="button-primary" type="submit" disabled={form.processing}>
                    {form.processing ? 'Sending link…' : 'Send reset link'}
                </button>
            </form>
            <Link className="auth-back-link" href="/login">
                Back to sign in
            </Link>
        </AuthFrame>
    );
}
