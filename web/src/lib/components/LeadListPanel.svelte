<script lang="ts">
	import StatusState from '#lib/components/StatusState.svelte';
	import { formatOwnerLabel } from '#lib/preview/synthetic.ts';
	import { workspaceUi } from '#lib/stores/workspace.svelte.ts';
	import {
		MAX_CLIENT_PAGE_LIMIT,
		PIPELINE_STAGES,
		type LeadStage,
		type MaskedLead
	} from '#lib/types.ts';

	let {
		leads,
		totalInScope,
		selectedLeadId,
		stageFilter,
		limit,
		offset,
		loading,
		errorMessage,
		onSelectLead,
		onFilterChange,
		onPageChange,
		onRetry
	}: {
		leads: MaskedLead[];
		totalInScope: number;
		selectedLeadId: string | null;
		stageFilter: LeadStage | '';
		limit: number;
		offset: number;
		loading: boolean;
		errorMessage: string | null;
		onSelectLead: (lead: MaskedLead) => void;
		onFilterChange: (stage: LeadStage | '') => void;
		onPageChange: (nextOffset: number) => void;
		onRetry?: () => void;
	} = $props();

	function stageLabel(stage: LeadStage): string {
		return PIPELINE_STAGES.find((s) => s.id === stage)?.label ?? stage;
	}

	let searchQuery = $state('');

	let visibleLeads = $derived.by(() => {
		const q = (searchQuery.trim() || workspaceUi.quickSearch.trim()).toLowerCase();
		if (!q) return leads;
		return leads.filter(
			(l) =>
				l.display_name.toLowerCase().includes(q) ||
				l.programme.toLowerCase().includes(q) ||
				l.source.toLowerCase().includes(q) ||
				l.id.toLowerCase().includes(q)
		);
	});

	let isDeniedError = $derived(
		Boolean(errorMessage && (errorMessage.startsWith('HTTP 401:') || errorMessage.startsWith('HTTP 403:')))
	);
</script>

<section id="leads-section" class="card list-panel" aria-labelledby="lead-queue-heading">
	<div class="list-header">
		<div>
			<h2 id="lead-queue-heading">Scoped Leads</h2>
			<p class="small-muted subtext">
				Bounded page size ({Math.min(limit, MAX_CLIENT_PAGE_LIMIT)} max 50). No bulk export.
			</p>
		</div>
		<span class="badge badge-accent">{totalInScope} in scope</span>
	</div>

	<div class="filter-row">
		<div class="field filter-field">
			<label for="lead-search">Search loaded leads</label>
			<input
				id="lead-search"
				type="search"
				bind:value={searchQuery}
				placeholder="Name, programme, or source"
			/>
		</div>
		<div class="field filter-field">
			<label for="stage-filter">Filter by stage</label>
			<select
				id="stage-filter"
				value={stageFilter}
				onchange={(e) => onFilterChange((e.currentTarget.value as LeadStage | '') ?? '')}
			>
				<option value="">All stages</option>
				{#each PIPELINE_STAGES as s}
					<option value={s.id}>{s.label}</option>
				{/each}
			</select>
		</div>
	</div>

	{#if loading}
		<StatusState kind="loading" message="Loading scoped masked leads..." />
	{:else if errorMessage}
		<StatusState
			kind={isDeniedError ? 'denied' : 'error'}
			title={isDeniedError ? 'Access Restricted' : 'Unable to Load Leads'}
			message={errorMessage}
			{onRetry}
		/>
	{:else if visibleLeads.length === 0}
		<StatusState kind="empty" message="No leads match the current scope, search, or stage filter." />
	{:else}
		<ul class="lead-list" aria-label="Masked leads list">
			{#each visibleLeads as lead (lead.id)}
				<li>
					<button
						type="button"
						class={['lead-item', lead.id === selectedLeadId && 'selected']}
						aria-pressed={lead.id === selectedLeadId}
						onclick={() => onSelectLead(lead)}
					>
						<div class="lead-top">
							<strong>{lead.display_name}</strong>
							<span class="badge badge-accent">{stageLabel(lead.stage)}</span>
						</div>
						<div class="lead-meta">
							<span>{lead.programme} · {formatOwnerLabel(lead.owner_id)}</span>
							<span class="mono">{lead.masked_phone ?? lead.masked_email ?? 'Masked'}</span>
						</div>
					</button>
				</li>
			{/each}
		</ul>

		<div class="pagination-row">
			<button
				type="button"
				class="btn btn-secondary"
				disabled={offset === 0}
				onclick={() => onPageChange(Math.max(0, offset - limit))}
			>
				Previous
			</button>
			<span class="small-muted page-info">
				Showing {offset + 1}–{Math.min(offset + leads.length, totalInScope)} of {totalInScope}
			</span>
			<button
				type="button"
				class="btn btn-secondary"
				disabled={offset + leads.length >= totalInScope}
				onclick={() => onPageChange(offset + limit)}
			>
				Next
			</button>
		</div>
	{/if}
</section>

<style>
	h2 {
		margin: 0;
		font-size: 16px;
		font-weight: 600;
	}

	.subtext {
		margin: 0.2rem 0 0;
	}

	.list-panel {
		display: flex;
		flex-direction: column;
		gap: 0.9rem;
	}

	.list-header {
		display: flex;
		align-items: flex-start;
		justify-content: space-between;
		gap: 0.5rem;
	}

	.filter-row {
		display: flex;
		flex-direction: column;
		gap: 0.65rem;
	}

	.filter-field {
		width: 100%;
	}

	.lead-list {
		list-style: none;
		padding: 0;
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.lead-item {
		width: 100%;
		text-align: left;
		background: var(--card);
		border: 1px solid var(--border);
		border-radius: 12px;
		padding: 0.75rem 0.85rem;
		cursor: pointer;
		font: inherit;
		color: inherit;
		transition: border-color 0.15s ease, background-color 0.15s ease;
	}

	.lead-item:hover {
		background: var(--bg);
		border-color: var(--border-strong);
	}

	.lead-item.selected {
		background: var(--primary-soft);
		border-color: var(--primary);
	}

	.lead-top {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 0.5rem;
	}

	.lead-meta {
		display: flex;
		justify-content: space-between;
		gap: 0.5rem;
		margin-top: 0.35rem;
		font-size: 12px;
		color: var(--muted);
	}

	.pagination-row {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		padding-top: 0.65rem;
		border-top: 1px solid var(--border);
	}
</style>
