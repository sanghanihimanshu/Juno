import type { FormEvent } from 'react';
import { Link, useForm } from '@inertiajs/react';
import SetupFrame from '../../components/SetupFrame';

interface BlueprintOption {
    id: number;
    slug: string;
    name: string;
    description: string;
    modules: string[];
}

interface Props {
    blueprints: BlueprintOption[];
}

export default function BlueprintPage({ blueprints }: Props) {
    const form = useForm({ blueprint_id: '' });
    const selected = blueprints.find((blueprint) => String(blueprint.id) === form.data.blueprint_id);

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/setup/blueprint');
    }

    return (
        <SetupFrame
            step={3}
            kicker="First run · blueprint"
            title="Choose a useful starting point."
            description="A blueprint proposes modules for your kind of work. Review the included capabilities before anything is applied."
            contextTitle={selected?.name ?? 'Your starting point'}
            contextDescription={selected?.description ?? 'Choose a blueprint to see its included modules.'}
            contextItems={[
                { label: 'Blueprint', value: selected?.name ?? 'Not selected' },
                { label: 'Modules', value: selected ? `${selected.modules.length} included` : 'Choose to preview' },
            ]}
            modules={selected?.modules ?? []}
        >
            {blueprints.length === 0 ? (
                <div className="setup-form">
                    <div className="callout" role="status">
                        No active blueprints are available. Ask the instance administrator to review the catalog.
                    </div>
                    <Link className="button-secondary" href="/setup/organization">
                        Back to organization
                    </Link>
                </div>
            ) : (
                <form className="setup-form" onSubmit={submit}>
                    <fieldset className="blueprint-fieldset">
                        <legend className="field-legend">Starting point</legend>
                        <div className="blueprint-options">
                            {blueprints.map((blueprint) => (
                                <label
                                    className={`blueprint-option ${form.data.blueprint_id === String(blueprint.id) ? 'selected' : ''}`}
                                    key={blueprint.id}
                                >
                                    <input
                                        type="radio"
                                        name="blueprint_id"
                                        value={blueprint.id}
                                        checked={form.data.blueprint_id === String(blueprint.id)}
                                        onChange={() => form.setData('blueprint_id', String(blueprint.id))}
                                    />
                                    <span className="blueprint-copy">
                                        <strong>{blueprint.name}</strong>
                                        <span>{blueprint.description}</span>
                                        <span className="module-chips">
                                            {blueprint.modules.length > 0 ? (
                                                blueprint.modules.map((module) => (
                                                    <span className="module-chip" key={module}>
                                                        {module}
                                                    </span>
                                                ))
                                            ) : (
                                                <span className="module-chip">No modules preselected</span>
                                            )}
                                        </span>
                                    </span>
                                </label>
                            ))}
                        </div>
                        {form.errors.blueprint_id && (
                            <span className="field-error" role="alert">
                                {form.errors.blueprint_id}
                            </span>
                        )}
                    </fieldset>
                    <div className="button-row">
                        <Link className="button-secondary" href="/setup/organization">
                            Back
                        </Link>
                        <button className="button-primary" type="submit" disabled={form.processing || !selected}>
                            {form.processing ? 'Saving choice…' : 'Review blueprint'}
                        </button>
                    </div>
                </form>
            )}
        </SetupFrame>
    );
}
