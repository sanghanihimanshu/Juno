import type { FormEvent } from 'react';
import { Link, useForm } from '@inertiajs/react';
import SetupFrame from '../../components/SetupFrame';

interface Organization {
    name: string;
    country_code: string;
    timezone: string;
}

interface Props {
    organization: Organization | null;
}

export default function OrganizationPage({ organization }: Props) {
    const form = useForm({
        name: organization?.name ?? '',
        country_code: organization?.country_code ?? '',
        timezone: organization?.timezone ?? 'UTC',
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/setup/organization');
    }

    return (
        <SetupFrame
            step={2}
            kicker="First run · organization"
            title={organization ? 'Your organization is in place.' : 'Tell Juno about your organization.'}
            description="One installation serves one operating organization. Start with the essentials; legal entities and branches can be added later."
            contextTitle="A clear foundation for your work."
            contextDescription="Juno uses these settings to shape date, time, and business defaults for this installation."
            contextItems={[
                { label: 'Organization', value: form.data.name || 'Not set yet' },
                { label: 'Region', value: form.data.country_code || 'Not set yet' },
                { label: 'Time zone', value: form.data.timezone || 'Not set yet' },
            ]}
        >
            {organization ? (
                <div className="setup-form">
                    <div className="summary-list">
                        <div>
                            <span>Organization</span>
                            <strong>{organization.name}</strong>
                        </div>
                        <div>
                            <span>Country code</span>
                            <strong>{organization.country_code}</strong>
                        </div>
                        <div>
                            <span>Time zone</span>
                            <strong>{organization.timezone}</strong>
                        </div>
                    </div>
                    <Link className="button-primary" href="/setup/blueprint">
                        Continue to blueprint
                    </Link>
                </div>
            ) : (
                <form className="setup-form" onSubmit={submit}>
                    <div className="form-grid">
                        <div className="form-field full">
                            <label htmlFor="organization_name">Organization name</label>
                            <input
                                id="organization_name"
                                autoComplete="organization"
                                placeholder="e.g. Northline Studio"
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                aria-invalid={Boolean(form.errors.name)}
                                aria-describedby={form.errors.name ? 'organization_name_error' : undefined}
                            />
                            {form.errors.name && (
                                <span id="organization_name_error" className="field-error" role="alert">
                                    {form.errors.name}
                                </span>
                            )}
                        </div>
                        <div className="form-field">
                            <label htmlFor="country_code">Country code</label>
                            <input
                                id="country_code"
                                autoComplete="country"
                                maxLength={2}
                                placeholder="JP"
                                value={form.data.country_code}
                                onChange={(event) => form.setData('country_code', event.target.value.toUpperCase())}
                                aria-invalid={Boolean(form.errors.country_code)}
                                aria-describedby={form.errors.country_code ? 'country_code_error' : 'country_code_help'}
                            />
                            {form.errors.country_code ? (
                                <span id="country_code_error" className="field-error" role="alert">
                                    {form.errors.country_code}
                                </span>
                            ) : (
                                <span id="country_code_help" className="field-help">
                                    Two-letter ISO country code.
                                </span>
                            )}
                        </div>
                        <div className="form-field">
                            <label htmlFor="timezone">Time zone</label>
                            <input
                                id="timezone"
                                list="timezone-options"
                                autoComplete="off"
                                value={form.data.timezone}
                                onChange={(event) => form.setData('timezone', event.target.value)}
                                aria-invalid={Boolean(form.errors.timezone)}
                                aria-describedby={form.errors.timezone ? 'timezone_error' : 'timezone_help'}
                            />
                            <datalist id="timezone-options">
                                <option value="UTC" />
                                <option value="Asia/Tokyo" />
                                <option value="Asia/Kolkata" />
                                <option value="Asia/Singapore" />
                                <option value="Europe/London" />
                                <option value="Europe/Paris" />
                                <option value="America/New_York" />
                                <option value="America/Chicago" />
                                <option value="America/Los_Angeles" />
                                <option value="Australia/Sydney" />
                            </datalist>
                            {form.errors.timezone ? (
                                <span id="timezone_error" className="field-error" role="alert">
                                    {form.errors.timezone}
                                </span>
                            ) : (
                                <span id="timezone_help" className="field-help">
                                    Use an IANA zone such as Asia/Tokyo.
                                </span>
                            )}
                        </div>
                    </div>
                    <div className="callout">
                        Currency and fiscal calendar can be confirmed when the selected blueprint needs them.
                    </div>
                    <div className="button-row">
                        <Link className="button-secondary" href="/login">
                            Sign out
                        </Link>
                        <button className="button-primary" type="submit" disabled={form.processing}>
                            {form.processing ? 'Saving organization…' : 'Save and continue'}
                        </button>
                    </div>
                </form>
            )}
        </SetupFrame>
    );
}
