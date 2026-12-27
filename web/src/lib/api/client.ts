import {
	DEFAULT_CLIENT_PAGE_LIMIT,
	MAX_CLIENT_PAGE_LIMIT,
	type Channel,
	type HealthPayload,
	type LeadDetailResponse,
	type LeadStage,
	type LeadsListResponse,
	type MaskedLead,
	type TimelineInteraction,
	type AuditEvent,
	type RiskDispositionUpdateValue,
	type RiskEvaluationSummary,
	type RiskEvent,
	type TaskSummary,
	type StaffSessionResponse,
	type CounsellorSummary,
	type ManagerAnalyticsResponse
} from '#lib/types.ts';

export class ApiClientError extends Error {
	status: number;
	code: string;

	constructor(status: number, code: string, message: string) {
		super(message);
		this.status = status;
		this.code = code;
	}
}

function readCsrfCookie(): string | null {
	if (typeof document === 'undefined') return null;
	for (const part of document.cookie.split(';')) {
		const [k, v] = part.trim().split('=');
		if (k === 'pragya_csrf' && v) return decodeURIComponent(v);
	}
	return null;
}

async function requestJson<T>(url: string, init?: RequestInit): Promise<T> {
	const method = (init?.method ?? 'GET').toUpperCase();
	const isMutating = method !== 'GET' && method !== 'HEAD';
	const csrf = isMutating ? readCsrfCookie() : null;

	const res = await fetch(url, {
		...init,
		credentials: 'same-origin',
		headers: {
			'content-type': 'application/json',
			...(csrf ? { 'x-csrf-token': csrf } : {}),
			...(init?.headers ?? {})
		}
	});

	const rawText = await res.text();
	let payload: Record<string, unknown> = {};
	if (rawText) {
		try {
			const parsed = JSON.parse(rawText);
			if (parsed && typeof parsed === 'object') {
				payload = parsed as Record<string, unknown>;
			}
		} catch {
			// Framework-level rejections (e.g. Axum 400/422) may return text/plain
			payload = {};
		}
	}

	if (!res.ok) {
		const code = typeof payload.error === 'string' ? payload.error : `http_${res.status}`;
		const plainTextFallback =
			rawText && typeof payload.message !== 'string' ? rawText.trim().slice(0, 240) : '';
		const message =
			typeof payload.message === 'string'
				? payload.message
				: plainTextFallback || `Request failed with HTTP ${res.status}`;
		throw new ApiClientError(res.status, code, message);
	}

	return payload as unknown as T;
}

export async function fetchHealth(): Promise<{ ok: boolean; status: number; data: HealthPayload }> {
	const res = await fetch('/api/health');
	const data = (await res.json()) as HealthPayload;
	return { ok: res.ok, status: res.status, data };
}

export async function fetchReadiness(): Promise<{
	ok: boolean;
	status: number;
	data: HealthPayload;
}> {
	const res = await fetch('/api/ready');
	const data = (await res.json()) as HealthPayload;
	return { ok: res.ok, status: res.status, data };
}

export async function fetchCurrentSession(): Promise<StaffSessionResponse> {
	return requestJson<StaffSessionResponse>('/api/auth/me');
}

export async function loginStaff(
	tenantSlug: string,
	email: string,
	password: string,
	deviceToken: string
): Promise<StaffSessionResponse> {
	return requestJson<StaffSessionResponse>('/api/auth/login', {
		method: 'POST',
		body: JSON.stringify({ tenant_slug: tenantSlug, email, password, device_token: deviceToken })
	});
}

export async function fetchCounsellors(teamId?: string): Promise<{ items: CounsellorSummary[] }> {
	const query = teamId ? `?team_id=${encodeURIComponent(teamId)}` : '';
	return requestJson<{ items: CounsellorSummary[] }>(`/api/counsellors${query}`);
}

export async function fetchManagerAnalytics(): Promise<ManagerAnalyticsResponse> {
	return requestJson<ManagerAnalyticsResponse>('/api/manager/analytics');
}

export async function logoutStaff(): Promise<void> {
	await requestJson('/api/auth/logout', { method: 'POST', body: '{}' });
}

export interface IntakePayload {
	display_name: string;
	programme: string;
	source: string;
	phone?: string;
	email?: string;
	consent_channels: Channel[];
}

export async function submitIntake(payload: IntakePayload): Promise<MaskedLead> {
	return requestJson<MaskedLead>('/api/intake', {
		method: 'POST',
		body: JSON.stringify(payload)
	});
}

export async function fetchLeads(params?: {
	limit?: number;
	offset?: number;
	stage?: LeadStage | '';
}): Promise<LeadsListResponse> {
	const requestedLimit = params?.limit ?? DEFAULT_CLIENT_PAGE_LIMIT;
	const boundedLimit = Math.max(1, Math.min(MAX_CLIENT_PAGE_LIMIT, requestedLimit));
	const offset = Math.max(0, params?.offset ?? 0);

	const qs = new URLSearchParams({
		limit: String(boundedLimit),
		offset: String(offset)
	});
	if (params?.stage) {
		qs.set('stage', params.stage);
	}

	return requestJson<LeadsListResponse>(`/api/leads?${qs.toString()}`);
}

export async function fetchLeadDetail(leadId: string): Promise<LeadDetailResponse> {
	return requestJson<LeadDetailResponse>(`/api/leads/${encodeURIComponent(leadId)}`);
}

export async function updateLeadStage(leadId: string, stage: LeadStage): Promise<MaskedLead> {
	return requestJson<MaskedLead>(`/api/leads/${encodeURIComponent(leadId)}/stage`, {
		method: 'PATCH',
		body: JSON.stringify({ stage })
	});
}

export async function assignLeadOwner(leadId: string, ownerId: string): Promise<MaskedLead> {
	return requestJson<MaskedLead>(`/api/leads/${encodeURIComponent(leadId)}/assign`, {
		method: 'POST',
		body: JSON.stringify({ owner_id: ownerId })
	});
}

export async function createLeadTask(
	leadId: string,
	payload: { title: string; due_at: string }
): Promise<TaskSummary> {
	return requestJson<TaskSummary>(`/api/leads/${encodeURIComponent(leadId)}/tasks`, {
		method: 'POST',
		body: JSON.stringify(payload)
	});
}

export async function completeLeadTask(leadId: string, taskId: string): Promise<void> {
	await requestJson<Record<string, never>>(
		`/api/leads/${encodeURIComponent(leadId)}/tasks/${encodeURIComponent(taskId)}/complete`,
		{
			method: 'POST',
			body: '{}'
		}
	);
}

export async function clearDuplicateReview(leadId: string): Promise<void> {
	await requestJson<Record<string, never>>(
		`/api/leads/${encodeURIComponent(leadId)}/duplicate-review`,
		{
			method: 'POST',
			body: '{}'
		}
	);
}

export async function fetchLeadTimeline(leadId: string): Promise<{ items: TimelineInteraction[] }> {
	const response = await requestJson<{ items: WireTimelineInteraction[] }>(
		`/api/leads/${encodeURIComponent(leadId)}/timeline`
	);
	return { items: response.items.map((item) => normalizeTimelineInteraction(item, leadId)) };
}

type WireTimelineInteraction = TimelineInteraction | {
	id: string;
	channel: Channel;
	direction: TimelineInteraction['direction'];
	status: TimelineInteraction['status'];
	simulated: boolean;
	summary: string;
	created_at: string;
};

function normalizeTimelineInteraction(item: WireTimelineInteraction, leadId: string): TimelineInteraction {
	if ('is_simulated' in item) return item;
	return {
		id: item.id,
		lead_id: leadId,
		channel: item.channel,
		direction: item.direction,
		status: item.status,
		is_simulated: item.simulated,
		redacted_summary: item.summary,
		provider_ref: null,
		created_at: item.created_at
	};
}

export async function dispatchChannelAction(
	leadId: string,
	payload: {
		channel: Channel;
		summary: string;
		idempotency_key: string;
	}
): Promise<TimelineInteraction> {
	const item = await requestJson<WireTimelineInteraction>(`/api/leads/${encodeURIComponent(leadId)}/actions`, {
		method: 'POST',
		body: JSON.stringify(payload)
	});
	return normalizeTimelineInteraction(item, leadId);
}

export async function fetchManagerAudit(limit = 20): Promise<{ items: AuditEvent[] }> {
	const bounded = Math.max(1, Math.min(MAX_CLIENT_PAGE_LIMIT, limit));
	return requestJson<{ items: AuditEvent[] }>(`/api/manager/audit?limit=${bounded}`);
}

export async function fetchManagerRisk(): Promise<{
	items: RiskEvent[];
	evaluation?: RiskEvaluationSummary | null;
}> {
	return requestJson<{ items: RiskEvent[]; evaluation?: RiskEvaluationSummary | null }>(
		'/api/manager/risk'
	);
}

export async function updateRiskDisposition(
	riskId: string,
	disposition: RiskDispositionUpdateValue
): Promise<RiskEvent> {
	return requestJson<RiskEvent>(`/api/manager/risk/${encodeURIComponent(riskId)}`, {
		method: 'PATCH',
		body: JSON.stringify({ disposition })
	});
}
