import { Link } from '@inertiajs/react';
import AuthFrame from '../../components/AuthFrame';

export default function ResetLinkExpired() {
    return (
        <AuthFrame
            title="Reset link expired"
            storyTitle="Let’s get you back in."
            storyCopy="Your workspace is still here. Request a fresh link to choose a new password."
        >
            <div className="auth-heading">
                <p className="eyebrow">ACCOUNT RECOVERY</p>
                <h1>This link has expired.</h1>
                <p>Reset links work once and expire after a short time. Request another to continue.</p>
            </div>
            <div className="auth-actions">
                <Link className="button-primary" href="/forgot-password">
                    Request a new link
                </Link>
                <Link className="auth-back-link" href="/login">
                    Back to sign in
                </Link>
            </div>
        </AuthFrame>
    );
}
