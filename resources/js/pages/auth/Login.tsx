import type { FormEvent } from 'react';
import { Link, useForm } from '@inertiajs/react';
import AuthFrame from '../../components/AuthFrame';

interface Props {
    organization_name: string | null;
}

export default function Login({ organization_name }: Props) {
    const form = useForm({
        email: '',
        password: '',
        remember: false,
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/login');
    }

    return (
        <AuthFrame
            title="Sign in"
            storyTitle="Your workspace, on your terms."
            storyCopy="Your organization runs this private installation. Access stays with its invited members."
        >
            <div className="auth-heading">
                <p className="eyebrow">MEMBER ACCESS</p>
                <h1>Welcome back.</h1>
                <p>Sign in to {organization_name ? `${organization_name}’s Juno workspace` : 'your Juno workspace'}.</p>
            </div>
            <form className="auth-form" onSubmit={submit}>
                <div className="form-field">
                    <label htmlFor="login_email">Email address</label>
                    <input
                        id="login_email"
                        type="email"
                        required
                        autoComplete="username"
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                        aria-invalid={Boolean(form.errors.email)}
                        aria-describedby={form.errors.email ? 'login_email_error' : undefined}
                    />
                    {form.errors.email && (
                        <span id="login_email_error" className="field-error" role="alert">
                            {form.errors.email}
                        </span>
                    )}
                </div>
                <div className="form-field">
                    <label htmlFor="login_password">Password</label>
                    <input
                        id="login_password"
                        type="password"
                        required
                        autoComplete="current-password"
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                        aria-invalid={Boolean(form.errors.password)}
                        aria-describedby={form.errors.password ? 'login_password_error' : undefined}
                    />
                    {form.errors.password && (
                        <span id="login_password_error" className="field-error" role="alert">
                            {form.errors.password}
                        </span>
                    )}
                </div>
                <div className="auth-options">
                    <label className="remember-option">
                        <input
                            type="checkbox"
                            checked={form.data.remember}
                            onChange={(event) => form.setData('remember', event.target.checked)}
                        />
                        <span>Remember me</span>
                    </label>
                    <Link href="/forgot-password">Forgot password?</Link>
                </div>
                <button className="button-primary" type="submit" disabled={form.processing}>
                    {form.processing ? 'Signing in…' : 'Sign in'}
                </button>
            </form>
            <div className="auth-note">
                <span className="status-dot" />
                <p>Ask your Juno administrator if you need access. Public sign-up is disabled.</p>
            </div>
        </AuthFrame>
    );
}
