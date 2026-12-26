export interface TaskMetrics {
	leadCaptureDurationMs: number | null;
	leadCaptureErrors: number;
	followUpDurationMs: number | null;
	followUpErrors: number;
}

class WorkspaceUiState {
	/**
	 * Client-only preview toggle for inspecting UI workflows when backend endpoints
	 * return 401/501/503 before Phase 3/4 completion. Never stored in localStorage.
	 */
	previewMode = $state(false);
	metrics = $state<TaskMetrics>({
		leadCaptureDurationMs: null,
		leadCaptureErrors: 0,
		followUpDurationMs: null,
		followUpErrors: 0
	});

	setPreviewMode(enabled: boolean) {
		this.previewMode = enabled;
	}

	recordLeadCapture(durationMs: number, hadError: boolean) {
		this.metrics.leadCaptureDurationMs = durationMs;
		if (hadError) this.metrics.leadCaptureErrors += 1;
	}

	recordFollowUp(durationMs: number, hadError: boolean) {
		this.metrics.followUpDurationMs = durationMs;
		if (hadError) this.metrics.followUpErrors += 1;
	}
}

export const workspaceUi = new WorkspaceUiState();
