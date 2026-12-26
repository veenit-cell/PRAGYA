<script lang="ts">
	import { ApiClientError, submitIntake } from '$lib/api/client';
	import MaskedContactCard from '$lib/components/MaskedContactCard.svelte';
	import { SYNTHETIC_TENANT_ID, TEAM_NORTH_ID } from '$lib/preview/synthetic';
	import { workspaceUi } from '$lib/stores/workspace.svelte';
	import { CHANNEL_CATALOG, type Channel, type MaskedLead } from '$lib/types';

	let displayName = $state('');
	let programme = $state('B.Tech Computer Science');
	let source = $state('web_form');
	let phone = $state('');
	let email = $state('');
	let consentChannels = $state<Channel[]>(['email']);

	let submitting = $state(false);
	let errorMessage = $state<string | null>(null);
	let createdLead = $state<MaskedLead | null>(null);
	let formStartedAt = $state(Date.now());

	function toggleConsent(ch: Channel) {
		if (consentChannels.includes(ch)) {
			consentChannels = consentChannels.filter((c) => c !== ch);
		} else {
			consentChannels = [...consentChannels, ch];
		}
	}

	function maskPreviewPhone(raw: string): string {
		const digits = raw.replace(/\D/g, '');
		const tail = digits.slice(-4) || '0000';
		return `******${tail}`;
	}

	function maskPreviewEmail(raw: string): string {
		const [local, domain] = raw.trim().toLowerCase().split('@');
		if (!local || !domain) return '***';
		return `${local[0]}***@${domain}`;
	}

	async function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		errorMessage = null;
		createdLead = null;

		const nameTrim = displayName.trim();
		const phoneTrim = phone.trim();
		const emailTrim = email.trim();

		if (!nameTrim) {
			errorMessage = 'Applicant display name is required.';
			workspaceUi.recordLeadCapture(Date.now() - formStartedAt, true);
			return;
		}
		if (!phoneTrim && !emailTrim) {
			errorMessage = 'Provide at least one synthetic contact identifier (phone or email).';
			workspaceUi.recordLeadCapture(Date.now() - formStartedAt, true);
			return;
		}

		if (workspaceUi.previewMode) {
			createdLead = {
				id: crypto.randomUUID(),
				tenant_id: SYNTHETIC_TENANT_ID,
				team_id: TEAM_NORTH_ID,
				owner_id: '00000000-0000-0000-2026-000200000004',
				display_name: nameTrim,
				programme: programme.trim(),
				source,
				stage: 'new',
				masked_phone: phoneTrim ? maskPreviewPhone(phoneTrim) : null,
				masked_email: emailTrim ? maskPreviewEmail(emailTrim) : null,
				created_at: new Date().toISOString(),
				updated_at: new Date().toISOString()
			};
			// Immediately clear raw contact values from browser component state
			phone = '';
			email = '';
			displayName = '';
			workspaceUi.recordLeadCapture(Date.now() - formStartedAt, false);
			formStartedAt = Date.now();
			return;
		}

		submitting = true;
		try {
			const res = await submitIntake({
				display_name: nameTrim,
				programme: programme.trim(),
				source,
				phone: phoneTrim || undefined,
				email: emailTrim || undefined,
				consent_channels: consentChannels
			});
			createdLead = res;
			phone = '';
			email = '';
			displayName = '';
			workspaceUi.recordLeadCapture(Date.now() - formStartedAt, false);
			formStartedAt = Date.now();
		} catch (err) {
			workspaceUi.recordLeadCapture(Date.now() - formStartedAt, true);
			errorMessage =
				err instanceof ApiClientError
					? `HTTP ${err.status}: ${err.message}`
					: 'Unable to submit synthetic lead to /api/intake.';
		} finally {
			submitting = false;
		}
	}
</script>

<div class="intake-grid">
	<section class="card" aria-labelledby="intake-heading">
		<h2 id="intake-heading">Public Admissions Intake (Synthetic Only)</h2>
		<p class="muted caption">
			Restricted public ingress (`POST /intake`). Use strictly fictional synthetic details (e.g.,
			`@example.edu`, `+91-00000-00199`). Raw inputs are cleared immediately after submission.
		</p>

		<form class="intake-form" onsubmit={handleSubmit}>
			<div class="field">
				<label for="intake-name">Applicant Name</label>
				<input
					id="intake-name"
					type="text"
					bind:value={displayName}
					placeholder="e.g., Riya Sharma (Synthetic)"
					disabled={submitting}
				/>
			</div>

			<div class="row-2">
				<div class="field">
					<label for="intake-programme">Programme</label>
					<input id="intake-programme" type="text" bind:value={programme} disabled={submitting} />
				</div>
				<div class="field">
					<label for="intake-source">Lead Source</label>
					<select id="intake-source" bind:value={source} disabled={submitting}>
						<option value="web_form">Web Form</option>
						<option value="campus_fair">Campus Fair</option>
						<option value="referral">Referral</option>
						<option value="walk_in">Walk-in Desk</option>
					</select>
				</div>
			</div>

			<div class="row-2">
				<div class="field">
					<label for="intake-phone">Synthetic Phone</label>
					<input
						id="intake-phone"
						type="tel"
						bind:value={phone}
						placeholder="+91-00000-00199"
						autocomplete="off"
						disabled={submitting}
					/>
				</div>
				<div class="field">
					<label for="intake-email">Synthetic Email</label>
					<input
						id="intake-email"
						type="email"
						bind:value={email}
						placeholder="applicant@example.edu"
						autocomplete="off"
						disabled={submitting}
					/>
				</div>
			</div>

			<fieldset class="consent-box">
				<legend>Communication Consent Channels</legend>
				<div class="consent-grid">
					{#each CHANNEL_CATALOG as ch}
						<label class="checkbox-label">
							<input
								type="checkbox"
								checked={consentChannels.includes(ch.id)}
								onchange={() => toggleConsent(ch.id)}
							/>
							<span>{ch.label}</span>
						</label>
					{/each}
				</div>
			</fieldset>

			{#if errorMessage}
				<p class="alert alert-err" role="alert">{errorMessage}</p>
			{/if}

			<div class="actions">
				<button type="submit" class="btn btn-primary" disabled={submitting}>
					{submitting ? 'Submitting...' : 'Capture & Auto-Assign Lead'}
				</button>
			</div>
		</form>
	</section>

	<div class="result-col">
		{#if createdLead}
			<div class="alert alert-ok" role="status">
				Lead captured and auto-assigned to counsellor <span class="mono">{createdLead.owner_id}</span>.
			</div>
			<MaskedContactCard lead={createdLead} />
		{:else}
			<section class="card empty-result">
				<h3>Masked Confirmation</h3>
				<p class="muted">
					After submission, only the opaque lead ID, allocated owner, and masked contact values are
					displayed here.
				</p>
			</section>
		{/if}
	</div>
</div>

<style>
	.intake-grid {
		display: grid;
		grid-template-columns: minmax(0, 1.2fr) minmax(0, 0.9fr);
		gap: 1.25rem;
		align-items: start;
	}

	@media (max-width: 900px) {
		.intake-grid {
			grid-template-columns: 1fr;
		}
	}

	h2 {
		margin: 0;
		font-size: 1.15rem;
	}

	h3 {
		margin: 0 0 0.4rem;
		font-size: 1rem;
	}

	.caption {
		margin: 0.25rem 0 0;
		font-size: 0.84rem;
	}

	.intake-form {
		margin-top: 1rem;
		display: flex;
		flex-direction: column;
		gap: 0.9rem;
	}

	.row-2 {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 0.75rem;
	}

	@media (max-width: 600px) {
		.row-2 {
			grid-template-columns: 1fr;
		}
	}

	.consent-box {
		border: 1px solid var(--border);
		border-radius: 8px;
		padding: 0.75rem 0.9rem;
		margin: 0;
	}

	.consent-box legend {
		font-size: 0.8125rem;
		font-weight: 600;
		padding: 0 0.35rem;
	}

	.consent-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
		gap: 0.5rem;
		margin-top: 0.35rem;
	}

	.checkbox-label {
		display: flex;
		align-items: center;
		gap: 0.45rem;
		font-size: 0.85rem;
		cursor: pointer;
	}

	.actions {
		display: flex;
		justify-content: flex-end;
	}

	.result-col {
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.empty-result {
		padding: 1.5rem;
	}

	.mono {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
	}
</style>
