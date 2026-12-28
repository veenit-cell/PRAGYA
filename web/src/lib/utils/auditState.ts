export type AuditLedgerDisplay =
	| { kind: 'loading'; message: string }
	| { kind: 'denied'; title: string; message: string }
	| { kind: 'error'; title: string; message: string }
	| { kind: 'empty'; message: string }
	| { kind: 'ready' };

export function isAccessDenialMessage(msg: string | null): boolean {
	return Boolean(msg && (msg.startsWith('HTTP 401:') || msg.startsWith('HTTP 403:')));
}

/** Maps audit ledger loading, denial (401/403), transport/5xx error, and true empty state cleanly. */
export function resolveAuditLedgerDisplay(options: {
	loading: boolean;
	auditError: string | null;
	eventCount: number;
}): AuditLedgerDisplay {
	if (options.loading) {
		return { kind: 'loading', message: 'Loading record-level audit ledger...' };
	}
	if (options.auditError) {
		if (isAccessDenialMessage(options.auditError)) {
			return {
				kind: 'denied',
				title: 'Audit Access Restricted',
				message: options.auditError
			};
		}
		return {
			kind: 'error',
			title: 'Audit Ledger Unavailable',
			message: options.auditError
		};
	}
	if (options.eventCount === 0) {
		return { kind: 'empty', message: 'No audit events returned.' };
	}
	return { kind: 'ready' };
}
