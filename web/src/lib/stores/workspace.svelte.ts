import type { MaskedLead, Role, SessionStatus } from '#lib/types.ts';

export interface TaskMetrics {
	leadCaptureDurationMs: number | null;
	leadCaptureErrors: number;
	followUpDurationMs: number | null;
	followUpErrors: number;
}

export interface UiToast {
	id: string;
	kind: 'ok' | 'warn' | 'err';
	message: string;
}

class WorkspaceUiState {
	/**
	 * Client-only preview toggle for inspecting UI workflows when backend endpoints
	 * return 401/501/503 before Phase 3/4 completion. Never stored in localStorage.
	 */
	previewMode = $state(false);
	/** Optional sidebar search sync and collapsed desktop state (memory-only). */
	quickSearch = $state('');
	sidebarCollapsed = $state(false);
	toasts = $state<UiToast[]>([]);
	/** Masked preview leads captured via IntakeForm while UI Preview is on (memory-only). */
	previewCreatedLeads = $state<MaskedLead[]>([]);
	/** In-memory staff session indicator derived strictly from API responses. */
	sessionStatus = $state<SessionStatus>('unknown');
	sessionRole = $state<Role | null>(null);
	sessionNotice = $state<string | null>(null);
	metrics = $state<TaskMetrics>({
		leadCaptureDurationMs: null,
		leadCaptureErrors: 0,
		followUpDurationMs: null,
		followUpErrors: 0
	});

	setPreviewMode(enabled: boolean) {
		this.previewMode = enabled;
	}

	setSessionAuthenticated(role: Role | null, notice: string | null = null) {
		this.sessionStatus = 'authenticated';
		this.sessionRole = role;
		this.sessionNotice = notice;
	}

	clearSession(status: SessionStatus = 'unauthenticated', notice: string | null = null) {
		this.sessionStatus = status;
		this.sessionRole = null;
		this.sessionNotice = notice;
	}

	applyHttpDenial(httpStatus: number, code: string, message: string) {
		const lower = `${code} ${message}`.toLowerCase();
		if (httpStatus === 401) {
			const nextStatus: SessionStatus =
				this.sessionStatus === 'authenticated' || lower.includes('expired')
					? 'expired'
					: 'unauthenticated';
			this.clearSession(nextStatus, message);
		} else if (httpStatus === 403) {
			if (lower.includes('revoked') || lower.includes('device') || lower.includes('network')) {
				this.sessionStatus = 'revoked';
				this.sessionNotice = message;
			} else {
				this.sessionStatus = 'denied';
				this.sessionNotice = message;
			}
		}
	}

	addPreviewLead(lead: MaskedLead) {
		this.previewCreatedLeads = [lead, ...this.previewCreatedLeads];
	}

	recordLeadCapture(durationMs: number, hadError: boolean) {
		this.metrics.leadCaptureDurationMs = durationMs;
		if (hadError) this.metrics.leadCaptureErrors += 1;
	}

	recordFollowUp(durationMs: number, hadError: boolean) {
		this.metrics.followUpDurationMs = durationMs;
		if (hadError) this.metrics.followUpErrors += 1;
	}

	addToast(kind: UiToast['kind'], message: string) {
		const id = `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
		this.toasts = [{ id, kind, message }, ...this.toasts].slice(0, 4);
	}

	dismissToast(id: string) {
		this.toasts = this.toasts.filter((t) => t.id !== id);
	}
}

export const workspaceUi = new WorkspaceUiState();
