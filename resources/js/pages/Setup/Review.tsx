import type { FormEvent } from 'react';
import { Link, useForm } from '@inertiajs/react';
import SetupFrame from '../../components/SetupFrame';

interface Organization {
    name: string;
    country_code: string;
    timezone: string;
}

interface Blueprint {
    name: string;
    description: string;
}

interface Props {
    ready: boolean;
    organization: Organization | null;
    blueprint: Blueprint | null;
    modules: string[];
}

export default function Review({ ready, organization, blueprint, modules }: Props) {
    const form = useForm<{ setup?: string }>({});

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/setup/complete');
    }

    return (
        <SetupFrame
            step={4}
            kicker="First run · review"
            title={ready ? 'Review before applying.' : 'Finish the previous steps.'}
            description={
                ready
                    ? 'Confirm your organization and the modules this blueprint proposes. Juno applies them only after you confirm.'
                    : 'Your organization and a blueprint are needed before the initial workspace can be created.'
            }
            contextTitle={organization?.name ?? 'Your organization'}
            contextDescription={blueprint?.description ?? 'Your setup summary will appear here.'}
            contextItems={[
                { label: 'Organization', value: organization?.name ?? 'Not set' },
                { label: 'Blueprint', value: blueprint?.name ?? 'Not selected' },
                { label: 'Time zone', value: organization?.timezone ?? 'Not set' },
            ]}
            modules={modules}
        >
            {ready && organization && blueprint ? (
                <form className="setup-form" onSubmit={submit}>
                    <dl className="summary-list">
                        <div>
                            <dt>Organization</dt>
                            <dd>{organization.name}</dd>
                        </div>
                        <div>
                            <dt>Country code</dt>
                            <dd>{organization.country_code}</dd>
                        </div>
                        <div>
                            <dt>Starting blueprint</dt>
                            <dd>{blueprint.name}</dd>
                        </div>
                        <div>
                            <dt>Modules to add</dt>
                            <dd>{modules.length ? modules.join(', ') : 'None — start with a blank workspace'}</dd>
                        </div>
                        <div>
                            <dt>Access</dt>
                            <dd>First account is the instance owner</dd>
                        </div>
                    </dl>
                    <div className="callout">
                        Applying is local to this installation. You can enable other modules and adapt workflows later.
                    </div>
                    <div className="button-row">
                        <Link className="button-secondary" href="/setup/blueprint">
                            Back to blueprint
                        </Link>
                        <button className="button-primary" type="submit" disabled={form.processing}>
                            {form.processing ? 'Applying setup…' : 'Apply and finish setup'}
                        </button>
                    </div>
                    {form.errors.setup && (
                        <p className="field-error" role="alert">
                            {form.errors.setup}
                        </p>
                    )}
                    <p className="field-help">Team invitations are optional and can be configured later.</p>
                </form>
            ) : (
                <div className="setup-form">
                    {!organization ? (
                        <Link className="button-primary" href="/setup/organization">
                            Set up organization
                        </Link>
                    ) : (
                        <Link className="button-primary" href="/setup/blueprint">
                            Choose a blueprint
                        </Link>
                    )}
                </div>
            )}
        </SetupFrame>
    );
}
