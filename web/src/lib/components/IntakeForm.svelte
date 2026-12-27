<script lang="ts">
	import { ApiClientError, submitIntake } from '#lib/api/client.ts';
	import IntakeHairlineMark from '#lib/components/IntakeHairlineMark.svelte';
	import MaskedContactCard from '#lib/components/MaskedContactCard.svelte';
	import {
		DEMO_REFERENCE_DATE,
		PREVIEW_COUNSELLOR_ID,
		SYNTHETIC_COURSES,
		SYNTHETIC_LEADS,
		SYNTHETIC_TENANT_ID,
		TEAM_NORTH_ID
	} from '#lib/preview/synthetic.ts';
	import { workspaceUi } from '#lib/stores/workspace.svelte.ts';
	import { CHANNEL_CATALOG, type Channel, type MaskedLead } from '#lib/types.ts';
	import {
		maskEmailPreview,
		maskPhonePreview,
		validateIntakeFields
	} from '#lib/utils/intake.ts';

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

	async function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		errorMessage = null;
		createdLead = null;

		const nameTrim = displayName.trim();
		const progTrim = programme.trim();
		const phoneTrim = phone.trim();
		const emailTrim = email.trim();

		const validationError = validateIntakeFields(nameTrim, progTrim, phoneTrim, emailTrim);
		if (validationError) {
			errorMessage = validationError;
			workspaceUi.recordLeadCapture(Date.now() - formStartedAt, true);
			return;
		}

		if (workspaceUi.previewMode) {
			const maskedP = phoneTrim ? maskPhonePreview(phoneTrim) : null;
			const maskedE = emailTrim ? maskEmailPreview(emailTrim) : null;
			const existing = [...workspaceUi.previewCreatedLeads, ...SYNTHETIC_LEADS].some(
				(l) =>
					(maskedP && l.masked_phone?.endsWith(maskedP.slice(-4))) ||
					(maskedE && l.masked_email === maskedE && l.display_name.toLowerCase() === nameTrim.toLowerCase())
			);
			if (existing) {
				errorMessage =
					'Possible duplicate synthetic lead detected in preview queue; review existing record instead of duplicating.';
				workspaceUi.recordLeadCapture(Date.now() - formStartedAt, true);
				return;
			}

			const newLead: MaskedLead = {
				id: crypto.randomUUID(),
				tenant_id: SYNTHETIC_TENANT_ID,
				team_id: TEAM_NORTH_ID,
				owner_id: PREVIEW_COUNSELLOR_ID,
				display_name: nameTrim,
				programme: progTrim,
				source,
				stage: 'new',
				masked_phone: maskedP,
				masked_email: maskedE,
				created_at: DEMO_REFERENCE_DATE,
				updated_at: DEMO_REFERENCE_DATE
			};
			workspaceUi.addPreviewLead(newLead);
			createdLead = newLead;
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
				programme: progTrim,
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
			if (err instanceof ApiClientError && err.status === 409) {
				errorMessage = `Duplicate review required: ${err.message}`;
			} else {
				errorMessage =
					err instanceof ApiClientError
						? `HTTP ${err.status}: ${err.message}`
						: 'Unable to submit synthetic lead to /api/intake.';
			}
		} finally {
			submitting = false;
		}
	}
</script>

<div class="intake-grid">
	<section class="dossier-sheet" aria-labelledby="intake-heading">
		<div class="sheet-header">
			<div class="sheet-header-copy">
				<span class="section-index">FORM 01 · ENQUIRY REGISTRATION</span>
				<h2 id="intake-heading">Public Admissions Intake (Synthetic Only)</h2>
				<p class="caption">
					Use strictly fictional synthetic details (e.g., <code>@example.edu</code>,
					<code>+91-00000-00199</code>). Raw identifiers wipe immediately upon submission.
				</p>
			</div>
		</div>

		<form class="intake-form" onsubmit={handleSubmit}>
			<div class="form-group">
				<div class="group-meta">01 · APPLICANT</div>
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
						<input
							id="intake-programme"
							type="text"
							list="intake-course-options"
							bind:value={programme}
							disabled={submitting}
						/>
						<datalist id="intake-course-options">
							{#each SYNTHETIC_COURSES as c}
								<option value={c.name}></option>
							{/each}
						</datalist>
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
			</div>

			<div class="form-group">
				<div class="group-meta">02 · CONTACT SEAL (ONE REQUIRED)</div>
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
			</div>

			<fieldset class="consent-box">
				<legend>03 · Communication Consent Channels</legend>
				<div class="consent-grid">
					{#each CHANNEL_CATALOG as ch}
						<label class={['consent-chip', consentChannels.includes(ch.id) && 'is-checked']}>
							<input
								type="checkbox"
								checked={consentChannels.includes(ch.id)}
								onchange={() => toggleConsent(ch.id)}
							/>
							<span class="chip-text">{ch.label}</span>
						</label>
					{/each}
				</div>
			</fieldset>

			{#if errorMessage}
				<p class="alert alert-err" role="alert">{errorMessage}</p>
			{/if}

			<div class="actions">
				<span class="submit-note">Memory-only preview or restricted API ingress</span>
				<button type="submit" class="btn-editorial" disabled={submitting}>
					{submitting ? 'Submitting...' : 'Capture & Auto-Assign Lead'}
				</button>
			</div>
		</form>
	</section>

	<aside class="vault-rail" aria-label="Privacy Seal & Masked Confirmation">
		<div class="rail-panel">
			<IntakeHairlineMark />

			{#if createdLead}
				<div class="receipt-body">
					<div class="receipt-status" role="status">
						<span class="status-dot" aria-hidden="true"></span>
						<div>
							<strong>Allocation Confirmed</strong>
							<p>
								Assigned to counsellor <span class="mono">{createdLead.owner_id}</span>.
							</p>
							{#if createdLead.duplicate_review_pending}
								<p class="duplicate-note" role="status">
									Possible Duplicate Flagged for Manager Review (both records preserved).
								</p>
							{/if}
						</div>
					</div>
					<MaskedContactCard lead={createdLead} />
				</div>
			{:else}
				<div class="protocol-body">
					<h3>Masked Confirmation</h3>
					<p class="rail-intro">
						After submission, only the opaque lead ID, allocated owner, and masked contact values
						are displayed here.
					</p>

					<ol class="protocol-list">
						<li>
							<span class="step-num">01</span>
							<div>
								<strong>Immediate Input Wipe</strong>
								<span>Raw phone &amp; email fields clear on submit; zero Web Storage retention.</span>
							</div>
						</li>
						<li>
							<span class="step-num">02</span>
							<div>
								<strong>Vault AEAD Sealing</strong>
								<span>Live ingress encrypts identifiers into the restricted PostgreSQL vault role.</span>
							</div>
						</li>
						<li>
							<span class="step-num">03</span>
							<div>
								<strong>Scoped Masked Receipt</strong>
								<span>Staff workspaces receive masked suffixes (<code>******0199</code>) only.</span>
							</div>
						</li>
					</ol>
				</div>
			{/if}
		</div>
	</aside>
</div>

<style>
	.intake-grid {
		display: grid;
		grid-template-columns: minmax(0, 1.35fr) minmax(0, 0.9fr);
		gap: 1.5rem;
		align-items: start;
	}

	@media (max-width: 900px) {
		.intake-grid {
			grid-template-columns: 1fr;
		}
	}

	.dossier-sheet {
		background: var(--card);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		box-shadow: var(--shadow-sm);
		padding: 1.5rem;
	}

	.sheet-header {
		border-bottom: 1px solid var(--border);
		padding-bottom: 1rem;
		margin-bottom: 1.2rem;
	}

	.section-index {
		display: block;
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.06em;
		color: var(--muted);
		margin-bottom: 0.35rem;
	}

	h2 {
		margin: 0;
		font-size: 18px;
		font-weight: 600;
		color: var(--text);
	}

	h3 {
		margin: 0 0 0.4rem;
		font-size: 16px;
		font-weight: 600;
		color: var(--text);
	}

	.caption {
		margin: 0.3rem 0 0;
		font-size: 13px;
		color: var(--muted);
		line-height: 1.45;
	}

	.caption code,
	.protocol-list code {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
		font-size: 12px;
		background: var(--bg);
		padding: 0.08rem 0.35rem;
		border-radius: 4px;
		border: 1px solid var(--border);
	}

	.intake-form {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.form-group {
		display: flex;
		flex-direction: column;
		gap: 0.8rem;
	}

	.group-meta {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
		font-size: 0.6875rem;
		font-weight: 600;
		letter-spacing: 0.07em;
		color: #6b675e;
	}

	.dossier-sheet :global(.field label) {
		font-size: 0.8rem;
		font-weight: 600;
		color: #262d38;
	}

	.dossier-sheet :global(.field input),
	.dossier-sheet :global(.field select) {
		border-radius: 5px;
		border: 1px solid var(--hairline-strong, #c2bba9);
		background: #ffffff;
		padding: 0.56rem 0.72rem;
		font-size: 0.875rem;
		transition: border-color 0.15s ease, box-shadow 0.15s ease;
	}

	.dossier-sheet :global(.field input:focus),
	.dossier-sheet :global(.field select:focus) {
		border-color: var(--cobalt, #1b43a8);
		box-shadow: 0 0 0 3px rgba(27, 67, 168, 0.1);
		outline: none;
	}

	.row-2 {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 0.85rem;
	}

	@media (max-width: 600px) {
		.row-2 {
			grid-template-columns: 1fr;
		}
	}

	.consent-box {
		border: 0;
		border-top: 1px solid var(--border);
		padding: 1rem 0 0;
		margin: 0;
	}

	.consent-box legend {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
		font-size: 11px;
		font-weight: 600;
		letter-spacing: 0.06em;
		text-transform: uppercase;
		color: var(--muted);
		padding: 0 0.35rem 0 0;
	}

	.consent-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(145px, 1fr));
		gap: 0.5rem;
		margin-top: 0.55rem;
	}

	.consent-chip {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-height: 40px;
		font-size: 13px;
		font-weight: 500;
		color: var(--text);
		background: var(--card);
		border: 1px solid var(--border);
		border-radius: 10px;
		padding: 0.48rem 0.7rem;
		cursor: pointer;
		transition: border-color 0.15s ease, background-color 0.15s ease;
	}

	.consent-chip:hover {
		border-color: var(--border-strong);
		background: var(--bg);
	}

	.consent-chip.is-checked {
		border-color: var(--primary);
		background: var(--primary-soft);
		color: var(--primary-ink);
	}

	.consent-chip input {
		accent-color: var(--primary);
		margin: 0;
	}

	.actions {
		border-top: 1px solid var(--border);
		padding-top: 1.05rem;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.85rem;
		flex-wrap: wrap;
	}

	.submit-note {
		font-size: 12px;
		color: var(--muted);
	}

	.btn-editorial {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-height: 40px;
		font: inherit;
		font-size: 14px;
		font-weight: 600;
		color: #ffffff;
		background: var(--primary);
		border: 1px solid var(--primary);
		border-radius: 12px;
		padding: 0 1.2rem;
		cursor: pointer;
		transition: background-color 0.15s ease;
	}

	.btn-editorial:hover:not(:disabled) {
		background: var(--primary-hover);
		border-color: var(--primary-hover);
	}

	.btn-editorial:focus-visible {
		outline: 2px solid var(--primary-hover);
		outline-offset: 2px;
	}

	.btn-editorial:disabled {
		opacity: 0.58;
		cursor: not-allowed;
	}

	.vault-rail {
		display: flex;
		flex-direction: column;
	}

	.duplicate-note {
		margin: 0.35rem 0 0;
		font-size: 12px;
		font-weight: 600;
		color: var(--warn);
	}

	.rail-panel {
		background: var(--card);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		box-shadow: var(--shadow-sm);
		overflow: hidden;
	}

	.protocol-body,
	.receipt-body {
		padding: 1.15rem 1.25rem 1.35rem;
	}

	.receipt-body {
		display: flex;
		flex-direction: column;
		gap: 0.9rem;
	}

	.rail-intro {
		margin: 0;
		font-size: 13px;
		line-height: 1.5;
		color: var(--muted);
	}

	.protocol-list {
		list-style: none;
		padding: 0;
		margin: 1rem 0 0;
		border-top: 1px solid var(--border);
	}

	.protocol-list li {
		display: grid;
		grid-template-columns: 24px minmax(0, 1fr);
		gap: 0.65rem;
		padding: 0.72rem 0;
		border-bottom: 1px solid var(--border);
		font-size: 13px;
	}

	.protocol-list li:last-child {
		border-bottom: 0;
		padding-bottom: 0;
	}

	.step-num {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
		font-size: 12px;
		font-weight: 600;
		color: var(--muted);
		padding-top: 0.1rem;
	}

	.protocol-list strong {
		display: block;
		color: var(--text);
		margin-bottom: 0.12rem;
	}

	.protocol-list span {
		color: var(--muted);
		line-height: 1.4;
	}

	.receipt-status {
		display: flex;
		align-items: flex-start;
		gap: 0.6rem;
		background: var(--ok-soft);
		border: 1px solid #BBF7D0;
		border-radius: 12px;
		padding: 0.75rem 0.9rem;
		font-size: 13px;
		color: var(--ok);
	}

	.receipt-status strong {
		display: block;
		margin-bottom: 0.15rem;
	}

	.receipt-status p {
		margin: 0;
		word-break: break-all;
	}

	.status-dot {
		width: 8px;
		height: 8px;
		border-radius: 999px;
		background: var(--success);
		margin-top: 0.35rem;
		flex-shrink: 0;
	}

	.mono {
		font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
	}

	@media (prefers-reduced-motion: reduce) {
		.consent-chip,
		.btn-editorial,
		.dossier-sheet :global(.field input),
		.dossier-sheet :global(.field select) {
			transition: none;
		}
	}
</style>
