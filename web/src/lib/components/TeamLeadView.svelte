<script lang="ts">
	import { untrack } from 'svelte';
	import {
		ApiClientError,
		assignLeadOwner,
		fetchCounsellors,
		fetchLeads,
		updateLeadStage
	} from '#lib/api/client.ts';
	import LeadListPanel from '#lib/components/LeadListPanel.svelte';
	import MaskedContactCard from '#lib/components/MaskedContactCard.svelte';
	import PipelineBoard from '#lib/components/PipelineBoard.svelte';
	import {
		SYNTHETIC_STAFF,
		TEAM_NORTH_ID,
		scopePreviewLeadsForRole
	} from '#lib/preview/synthetic.ts';
	import { workspaceUi } from '#lib/stores/workspace.svelte.ts';
	import {
		DEFAULT_CLIENT_PAGE_LIMIT,
		PIPELINE_STAGES,
		type LeadStage,
		type MaskedLead,
		type CounsellorSummary
	} from '#lib/types.ts';
	import { eligibleTeamCounsellors } from '#lib/utils/teamScope.ts';
	const UUID_PATTERN = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

	let leads = $state<MaskedLead[]>([]);
	let totalInScope = $state(0);
	let stageFilter = $state<LeadStage | ''>('');
	let offset = $state(0);
	let loadingList = $state(false);
	let listError = $state<string | null>(null);

	let selectedLead = $state<MaskedLead | null>(null);
	let targetOwnerId = $state('');
	let assigning = $state(false);
	let assignFeedback = $state<string | null>(null);
	let assignError = $state<string | null>(null);
	let stageFeedback = $state<string | null>(null);
	let stageError = $state<string | null>(null);
	let liveCounsellors = $state<CounsellorSummary[]>([]);
	let directoryLoaded = $state(false);
	let directoryLoading = $state(false);
	let directoryError = $state<string | null>(null);

	let teamCounsellors = $derived(eligibleTeamCounsellors(SYNTHETIC_STAFF, selectedLead?.team_id));
	let visibleOwnerIds = $derived(
		[...new Set(leads.filter((lead) => lead.team_id === selectedLead?.team_id && lead.owner_id).map((lead) => lead.owner_id as string))]
	);
	let eligibleLiveCounsellors = $derived(
		liveCounsellors.filter((staff) => staff.team_id === selectedLead?.team_id)
	);

	async function loadDirectory() {
		if (workspaceUi.previewMode || directoryLoading) return;
		directoryLoading = true;
		directoryError = null;
		try {
			const result = await fetchCounsellors();
			liveCounsellors = result.items;
			directoryLoaded = true;
			const eligible = result.items.filter((staff) => staff.team_id === selectedLead?.team_id);
			if (selectedLead && !eligible.some((staff) => staff.id === targetOwnerId)) {
				targetOwnerId = eligible[0]?.id ?? '';
			}
		} catch (err) {
			directoryLoaded = false;
			liveCounsellors = [];
			directoryError = err instanceof ApiClientError
				? `Counsellor directory unavailable (HTTP ${err.status}). Enter a known UUID; the server validates team membership.`
				: 'Counsellor directory unavailable. Enter a known UUID; the server validates team membership.';
		} finally {
			directoryLoading = false;
		}
	}

	let scopedPreviewAll = $derived(
		workspaceUi.previewMode
			? scopePreviewLeadsForRole('team_lead', workspaceUi.allPreviewLeads.filter((l) => l.team_id === TEAM_NORTH_ID))
			: leads
	);

	let teamWorkload = $derived.by(() => {
		if (!workspaceUi.previewMode) return [];
		const teamIds = new Set(teamCounsellors.map((c) => c.id));
		return workspaceUi.previewDashboardMetrics.counsellor_performance.filter((row) =>
			teamIds.has(row.user_id)
		);
	});

	let stageCounts = $derived.by(() => {
		const source = workspaceUi.previewMode
			? workspaceUi.allPreviewLeads.filter((l) => l.team_id === TEAM_NORTH_ID)
			: leads;
		return PIPELINE_STAGES.map((stage) => ({
			label: stage.label,
			count: source.filter((l) => l.stage === stage.id).length
		}));
	});

	let stageCountsMap = $derived.by(() => {
		const source = workspaceUi.previewMode
			? workspaceUi.allPreviewLeads.filter((l) => l.team_id === TEAM_NORTH_ID)
			: leads;
		const map: Partial<Record<LeadStage, number>> = {};
		for (const s of PIPELINE_STAGES) map[s.id] = 0;
		for (const l of source) map[l.stage] = (map[l.stage] ?? 0) + 1;
		return map;
	});

	async function loadTeamLeads() {
		assignFeedback = null;
		assignError = null;
		if (workspaceUi.previewMode) {
			void scopedPreviewAll;
			const all = workspaceUi.allPreviewLeads.filter(
				(l) => l.team_id === TEAM_NORTH_ID && (!stageFilter || l.stage === stageFilter)
			);
			totalInScope = all.length;
			leads = all.slice(offset, offset + DEFAULT_CLIENT_PAGE_LIMIT);
			listError = null;
			if (leads[0] && !leads.some((l) => l.id === selectedLead?.id)) {
				selectedLead = leads[0];
				targetOwnerId = leads[0].owner_id ?? teamCounsellors[0]?.id ?? '';
			} else if (leads.length === 0) {
				selectedLead = null;
			}
			return;
		}

		if (!directoryLoaded) void loadDirectory();
		loadingList = true;
		listError = null;
		try {
			const res = await fetchLeads({
				limit: DEFAULT_CLIENT_PAGE_LIMIT,
				offset,
				stage: stageFilter
			});
			leads = res.items;
			totalInScope = res.total_in_scope;
			if (res.items[0] && !res.items.some((l) => l.id === selectedLead?.id)) {
				selectedLead = res.items[0];
				targetOwnerId = !directoryLoaded
					? res.items[0].owner_id ?? ''
					: liveCounsellors.find((staff) => staff.id === res.items[0].owner_id)?.id ??
						liveCounsellors.find((staff) => staff.team_id === res.items[0].team_id)?.id ?? '';
			} else if (res.items.length === 0) {
				selectedLead = null;
			}
		} catch (err) {
			if (err instanceof ApiClientError) {
				workspaceUi.applyHttpDenial(err.status, err.code, err.message);
				listError = `HTTP ${err.status}: ${err.message}`;
			} else {
				listError = 'Unable to load team queue from backend API.';
			}
			leads = [];
			totalInScope = 0;
			selectedLead = null;
		} finally {
			loadingList = false;
		}
	}

	async function handleAssign(e: SubmitEvent) {
		e.preventDefault();
		if (!selectedLead || !targetOwnerId.trim()) {
			assignError = 'Select or enter a target counsellor UUID.';
			return;
		}
		if (!workspaceUi.previewMode && !UUID_PATTERN.test(targetOwnerId.trim())) {
			assignError = 'Enter a valid counsellor UUID.';
			return;
		}
		assignFeedback = null;
		assignError = null;

		if (workspaceUi.previewMode) {
			const targetStaff = SYNTHETIC_STAFF.find((s) => s.id === targetOwnerId);
			if (targetStaff && selectedLead.team_id && targetStaff.team_id !== selectedLead.team_id) {
				assignError = 'Forbidden: team leads may only assign leads within their own team.';
				return;
			}
			workspaceUi.updatePreviewLeadOwner(selectedLead.id, targetOwnerId);
			const updated = { ...selectedLead, owner_id: targetOwnerId };
			selectedLead = updated;
			leads = leads.map((l) => (l.id === updated.id ? updated : l));
			const label = targetStaff?.display_name ?? targetOwnerId;
			assignFeedback = `Preview lead assigned to ${label}.`;
			workspaceUi.addToast('ok', `Lead assigned to ${label}.`);
			return;
		}

		assigning = true;
		try {
			const updated = await assignLeadOwner(selectedLead.id, targetOwnerId.trim());
			selectedLead = updated;
			leads = leads.map((l) => (l.id === updated.id ? updated : l));
			assignFeedback = `Lead reassigned to owner ${updated.owner_id}.`;
		} catch (err) {
			assignError =
				err instanceof ApiClientError
					? `HTTP ${err.status}: ${err.message}`
					: 'Assignment failed.';
		} finally {
			assigning = false;
		}
	}

	async function handleStageUpdate(nextStage: LeadStage) {
		if (!selectedLead) return;
		stageFeedback = null;
		stageError = null;
		if (workspaceUi.previewMode) {
			workspaceUi.updatePreviewLeadStage(selectedLead.id, nextStage);
			const updated = { ...selectedLead, stage: nextStage };
			selectedLead = updated;
			leads = leads.map((l) => (l.id === updated.id ? updated : l));
			stageFeedback = `Preview stage updated to '${nextStage}'.`;
			return;
		}
		try {
			const updated = await updateLeadStage(selectedLead.id, nextStage);
			selectedLead = updated;
			leads = leads.map((l) => (l.id === updated.id ? updated : l));
			stageFeedback = `Stage updated to '${updated.stage}'.`;
		} catch (err) {
			stageError =
				err instanceof ApiClientError
					? `HTTP ${err.status}: ${err.message}`
					: 'Stage update failed.';
		}
	}

	$effect(() => {
		workspaceUi.previewMode;
		untrack(() => {
			loadTeamLeads();
		});
	});
</script>

<div class="team-layout">
	<section class="card summary-strip" aria-labelledby="team-summary-heading">
		<div class="summary-head">
			<div>
				<h2 id="team-summary-heading">Team Queue Summary</h2>
				<p class="muted caption">Counts reflect only leads currently loaded in team scope.</p>
			</div>
			<button type="button" class="btn btn-secondary" onclick={loadTeamLeads}>Refresh Queue</button>
		</div>
			<div class="stage-counts">
			{#each stageCounts as item}
				<div class="count-chip">
					<span class="muted">{item.label}</span>
					<strong>{item.count}</strong>
				</div>
			{/each}
		</div>

		{#if workspaceUi.previewMode && teamWorkload.length > 0}
			<div class="workload-block">
				<div class="workload-head">
					<span class="small-muted">Team Counsellor Workload (from active `demo_master.json` queue)</span>
					<span class="badge">Simulated Team Metrics</span>
				</div>
				<div class="workload-grid">
					{#each teamWorkload as member (member.user_id)}
						<div class="workload-chip">
							<strong>{member.name}</strong>
							<span class="small-muted">
								{member.assigned} assigned · {member.converted} enrolled · {member.pending_tasks} open tasks
							</span>
						</div>
					{/each}
				</div>
			</div>
		{/if}
	</section>

	<div class="workspace-grid">
		<LeadListPanel
			{leads}
			{totalInScope}
			selectedLeadId={selectedLead?.id ?? null}
			{stageFilter}
			limit={DEFAULT_CLIENT_PAGE_LIMIT}
			{offset}
			loading={loadingList}
			errorMessage={listError}
			onRetry={loadTeamLeads}
			onSelectLead={(lead) => {
				selectedLead = lead;
				targetOwnerId = workspaceUi.previewMode || !directoryLoaded
					? lead.owner_id ?? ''
					: liveCounsellors.find((staff) => staff.id === lead.owner_id)?.id ??
						liveCounsellors.find((staff) => staff.team_id === lead.team_id)?.id ?? '';
				assignFeedback = null;
				assignError = null;
			}}
			onFilterChange={(s) => {
				stageFilter = s;
				offset = 0;
				loadTeamLeads();
			}}
			onPageChange={(next) => {
				offset = next;
				loadTeamLeads();
			}}
		/>

		<div class="detail-col">
			{#if selectedLead}
				<section class="card" aria-labelledby="assign-heading">
					<h3 id="assign-heading">Lead Allocation — {selectedLead.display_name}</h3>
					<p class="muted caption">
						Team leads may assign leads only to active counsellors within their own team.
					</p>

					<form class="assign-form" onsubmit={handleAssign}>
						<div class="field assign-field">
							<label for="assign-counsellor">Counsellor</label>
							{#if workspaceUi.previewMode}
								{#if teamCounsellors.length === 0}
									<p class="muted caption" role="status">
										No eligible counsellors are available for this lead's team.
									</p>
								{:else}
									<select id="assign-counsellor" bind:value={targetOwnerId} disabled={assigning}>
										{#each teamCounsellors as staff}
											<option value={staff.id}>{staff.display_name} ({staff.team_name})</option>
										{/each}
									</select>
								{/if}
							{:else if directoryLoaded && eligibleLiveCounsellors.length > 0}
								<select id="assign-counsellor" bind:value={targetOwnerId} disabled={assigning}>
									<option value="">Select an active counsellor</option>
									{#each eligibleLiveCounsellors as staff}
										<option value={staff.id}>{staff.display_name}</option>
									{/each}
								</select>
							{:else if directoryLoaded}
								<p class="muted caption" role="status">No active counsellors are available for this lead's team.</p>
							{:else if directoryLoading}
								<p class="muted caption" role="status">Loading active counsellors...</p>
							{:else}
								<input
									id="assign-counsellor"
									type="text"
									bind:value={targetOwnerId}
									placeholder="Target counsellor UUID"
									list="visible-team-owners"
									disabled={assigning}
								/>
								<datalist id="visible-team-owners">
									{#each visibleOwnerIds as ownerId}
										<option value={ownerId}></option>
									{/each}
								</datalist>
								<p class="muted caption" role="status">{directoryError ?? 'Active counsellor directory is not yet available.'}</p>
								<p class="muted caption">Suggestions are owners on this loaded page.</p>
							{/if}
						</div>
						<button
							type="submit"
							class="btn btn-primary"
							disabled={assigning || (workspaceUi.previewMode
								? teamCounsellors.length === 0
								: directoryLoaded ? eligibleLiveCounsellors.length === 0 : directoryLoading)}
						>
							{assigning ? 'Assigning...' : 'Assign Lead'}
						</button>
					</form>

					{#if assignFeedback}
						<p class="alert alert-ok feedback" role="status">{assignFeedback}</p>
					{/if}
					{#if assignError}
						<p class="alert alert-err feedback" role="alert">{assignError}</p>
					{/if}
				</section>

				<MaskedContactCard lead={selectedLead} />

				<PipelineBoard
					currentStage={selectedLead.stage}
					actorRole="team_lead"
					stageCounts={stageCountsMap}
					statusMessage={stageFeedback}
					errorMessage={stageError}
					onUpdateStage={handleStageUpdate}
				/>
			{:else}
				<div class="card empty-panel">
					<h3>Team Lead Queue</h3>
					<p class="muted">Select a team lead record from the queue to allocate or review follow-ups.</p>
				</div>
			{/if}
		</div>
	</div>
</div>

<style>
	.team-layout {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.summary-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 1rem;
		flex-wrap: wrap;
	}

	h2 {
		margin: 0;
		font-size: 1.15rem;
	}

	h3 {
		margin: 0;
		font-size: 1rem;
	}

	.caption {
		margin: 0.2rem 0 0;
		font-size: 0.8125rem;
	}

	.stage-counts {
		margin-top: 0.9rem;
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
		gap: 0.55rem;
	}

	.count-chip {
		background: var(--bg);
		border: 1px solid var(--border);
		border-radius: 12px;
		padding: 0.65rem 0.75rem;
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
		font-size: 12px;
	}

	.count-chip strong {
		font-size: 20px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.workload-block {
		margin-top: 0.9rem;
		padding-top: 0.85rem;
		border-top: 1px solid var(--border);
	}

	.workload-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		margin-bottom: 0.55rem;
		flex-wrap: wrap;
	}

	.workload-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
		gap: 0.55rem;
	}

	.workload-chip {
		background: var(--bg);
		border: 1px solid var(--border);
		border-radius: 10px;
		padding: 0.6rem 0.75rem;
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
		font-size: 13px;
	}

	.workspace-grid {
		display: grid;
		grid-template-columns: 340px minmax(0, 1fr);
		gap: 1.25rem;
		align-items: start;
	}

	@media (max-width: 900px) {
		.workspace-grid {
			grid-template-columns: 1fr;
		}
	}

	.detail-col {
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.assign-form {
		margin-top: 0.9rem;
		display: flex;
		align-items: flex-end;
		gap: 0.75rem;
		flex-wrap: wrap;
	}

	.assign-field {
		flex: 1;
		min-width: 240px;
	}

	.feedback {
		margin: 0.75rem 0 0;
	}

	.empty-panel {
		padding: 2rem;
		text-align: center;
	}
</style>
