<script lang="ts">
	import { PIPELINE_STAGES, type LeadStage, type Role } from '#lib/types.ts';

	let {
		currentStage,
		actorRole,
		updating = false,
		statusMessage = null,
		errorMessage = null,
		onUpdateStage
	}: {
		currentStage: LeadStage;
		actorRole: Role;
		updating?: boolean;
		statusMessage?: string | null;
		errorMessage?: string | null;
		onUpdateStage: (nextStage: LeadStage) => void;
	} = $props();

	let selectedNext = $state<LeadStage>('new');

	$effect(() => {
		const meta = PIPELINE_STAGES.find((s) => s.id === currentStage);
		const validNext = availableTransitions(meta?.nextStages ?? []);
		selectedNext = validNext[0] ?? currentStage;
	});

	function availableTransitions(nextStages: LeadStage[]): LeadStage[] {
		if (currentStage === 'closed_lost' && actorRole === 'counsellor') {
			return [];
		}
		return nextStages;
	}

	let currentMeta = $derived(PIPELINE_STAGES.find((s) => s.id === currentStage));
	let validNextStages = $derived(availableTransitions(currentMeta?.nextStages ?? []));
</script>

<section class="card" aria-labelledby="pipeline-heading">
	<div class="pipeline-header">
		<h3 id="pipeline-heading">Counselling Pipeline</h3>
		<span class="badge badge-accent">{currentMeta?.label ?? currentStage}</span>
	</div>

	<ol class="stage-track" aria-label="Admissions pipeline stages">
		{#each PIPELINE_STAGES as stage}
			<li
				class={['stage-step', stage.id === currentStage && 'active']}
				aria-current={stage.id === currentStage ? 'step' : undefined}
			>
				{stage.label}
			</li>
		{/each}
	</ol>

	{#if validNextStages.length > 0}
		<form
			class="transition-form"
			onsubmit={(e) => {
				e.preventDefault();
				onUpdateStage(selectedNext);
			}}
		>
			<div class="field transition-select">
				<label for="next-stage-select">Advance stage</label>
				<select id="next-stage-select" bind:value={selectedNext} disabled={updating}>
					{#each validNextStages as nextId}
						<option value={nextId}>
							{PIPELINE_STAGES.find((s) => s.id === nextId)?.label ?? nextId}
						</option>
					{/each}
				</select>
			</div>
			<button type="submit" class="btn btn-primary" disabled={updating}>
				{updating ? 'Updating...' : 'Update Stage'}
			</button>
		</form>

		<div class="quick-stage-row" role="group" aria-label="Keyboard quick stage transitions">
			<span class="muted quick-label">Quick transition:</span>
			{#each validNextStages as nextId}
				<button
					type="button"
					class="btn btn-secondary"
					disabled={updating}
					onclick={() => onUpdateStage(nextId)}
				>
					Move to {PIPELINE_STAGES.find((s) => s.id === nextId)?.label ?? nextId}
				</button>
			{/each}
		</div>
	{:else}
		<p class="muted terminal-note">
			No further transitions available for role <strong>{actorRole}</strong> from this stage.
		</p>
	{/if}

	{#if statusMessage}
		<p class="alert alert-ok feedback" role="status">{statusMessage}</p>
	{/if}
	{#if errorMessage}
		<p class="alert alert-err feedback" role="alert">{errorMessage}</p>
	{/if}
</section>

<style>
	h3 {
		margin: 0;
		font-size: 1rem;
	}

	.pipeline-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		margin-bottom: 0.85rem;
	}

	.stage-track {
		list-style: none;
		padding: 0;
		margin: 0;
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(110px, 1fr));
		gap: 0.4rem;
	}

	.stage-step {
		font-size: 0.75rem;
		font-weight: 600;
		padding: 0.45rem 0.5rem;
		border-radius: 6px;
		border: 1px solid var(--border);
		background: var(--surface-subtle);
		color: var(--text-muted);
		text-align: center;
	}

	.stage-step.active {
		background: var(--accent);
		color: #ffffff;
		border-color: var(--accent);
	}

	.transition-form {
		margin-top: 1rem;
		padding-top: 0.9rem;
		border-top: 1px solid var(--border);
		display: flex;
		align-items: flex-end;
		gap: 0.75rem;
		flex-wrap: wrap;
	}

	.transition-select {
		min-width: 220px;
		flex: 1;
	}

	.quick-stage-row {
		margin-top: 0.75rem;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.quick-label {
		font-size: 0.8rem;
	}

	.terminal-note {
		margin: 0.9rem 0 0;
		font-size: 0.85rem;
	}

	.feedback {
		margin: 0.75rem 0 0;
	}
</style>
