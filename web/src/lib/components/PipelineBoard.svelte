<script lang="ts">
	import ConfirmModal from '#lib/components/ConfirmModal.svelte';
	import { PIPELINE_STAGES, type LeadStage, type Role } from '#lib/types.ts';

	let {
		currentStage,
		actorRole,
		updating = false,
		statusMessage = null,
		errorMessage = null,
		stageCounts = {},
		onUpdateStage
	}: {
		currentStage: LeadStage;
		actorRole: Role;
		updating?: boolean;
		statusMessage?: string | null;
		errorMessage?: string | null;
		stageCounts?: Partial<Record<LeadStage, number>>;
		onUpdateStage: (nextStage: LeadStage) => void;
	} = $props();

	let selectedNext = $state<LeadStage>('new');
	let pendingDestructiveStage = $state<LeadStage | null>(null);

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

	function requestStageChange(nextStage: LeadStage) {
		if (nextStage === 'closed_lost') {
			pendingDestructiveStage = nextStage;
			return;
		}
		onUpdateStage(nextStage);
	}

	let currentMeta = $derived(PIPELINE_STAGES.find((s) => s.id === currentStage));
	let validNextStages = $derived(availableTransitions(currentMeta?.nextStages ?? []));
</script>

<section id="pipeline-section" class="card" aria-labelledby="pipeline-heading">
	<div class="pipeline-header">
		<div>
			<h3 id="pipeline-heading">Counselling Pipeline Kanban</h3>
			<p class="small-muted">Stage distribution in current scope with valid next transitions.</p>
		</div>
		<span class="badge badge-accent">{currentMeta?.label ?? currentStage}</span>
	</div>

	<ol class="kanban-track" aria-label="Admissions pipeline stages">
		{#each PIPELINE_STAGES as stage}
			<li
				class={['kanban-col', stage.id === currentStage && 'active']}
				aria-current={stage.id === currentStage ? 'step' : undefined}
			>
				<span class="col-name">{stage.label}</span>
				<span class={['badge', stage.id === currentStage ? 'badge-accent' : '']}>
					{stageCounts[stage.id] ?? (stage.id === currentStage ? 1 : 0)}
				</span>
			</li>
		{/each}
	</ol>

	{#if validNextStages.length > 0}
		<form
			class="transition-form"
			onsubmit={(e) => {
				e.preventDefault();
				requestStageChange(selectedNext);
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
			<span class="small-muted quick-label">Quick transition:</span>
			{#each validNextStages as nextId}
				<button
					type="button"
					class="btn btn-secondary"
					disabled={updating}
					onclick={() => requestStageChange(nextId)}
				>
					Move to {PIPELINE_STAGES.find((s) => s.id === nextId)?.label ?? nextId}
				</button>
			{/each}
		</div>
	{:else}
		<p class="small-muted terminal-note">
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

<ConfirmModal
	open={pendingDestructiveStage !== null}
	title="Move Lead to Closed Lost?"
	message="Counsellors cannot reopen a lead once moved to Closed Lost without Team Lead review."
	confirmLabel="Confirm Closed Lost"
	onCancel={() => (pendingDestructiveStage = null)}
	onConfirm={() => {
		const target = pendingDestructiveStage;
		pendingDestructiveStage = null;
		if (target) onUpdateStage(target);
	}}
/>

<style>
	h3 {
		margin: 0;
		font-size: 16px;
		font-weight: 600;
	}

	p {
		margin: 0.2rem 0 0;
	}

	.pipeline-header {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 0.75rem;
		margin-bottom: 1rem;
		flex-wrap: wrap;
	}

	.kanban-track {
		list-style: none;
		padding: 0;
		margin: 0;
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(118px, 1fr));
		gap: 0.5rem;
	}

	.kanban-col {
		padding: 0.65rem 0.6rem;
		border-radius: 12px;
		border: 1px solid var(--border);
		background: var(--bg);
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		justify-content: space-between;
		gap: 0.4rem;
		min-height: 70px;
	}

	.kanban-col.active {
		background: var(--primary-soft);
		border-color: var(--primary);
	}

	.col-name {
		font-size: 12px;
		font-weight: 600;
		color: var(--text);
		line-height: 1.3;
	}

	.transition-form {
		margin-top: 1rem;
		padding-top: 1rem;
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
		margin-top: 0.85rem;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.terminal-note {
		margin: 0.9rem 0 0;
	}

	.feedback {
		margin: 0.75rem 0 0;
	}
</style>
