import type { Channel, ConsentByChannel, ConsentStatus } from '#lib/types.ts';

export function consentForChannel(ch: Channel, consentByChannel: ConsentByChannel): ConsentStatus {
	return consentByChannel[ch] ?? 'unknown';
}

export function isChannelContactAvailable(
	ch: Channel,
	hasPhone: boolean,
	hasEmail: boolean
): boolean {
	if (ch === 'call' || ch === 'whatsapp' || ch === 'sms') return hasPhone;
	if (ch === 'email') return hasEmail;
	return true;
}

export function canDispatchChannel(
	ch: Channel,
	hasPhone: boolean,
	hasEmail: boolean,
	consentByChannel: ConsentByChannel
): { ok: boolean; reason?: string } {
	if (!isChannelContactAvailable(ch, hasPhone, hasEmail)) {
		return { ok: false, reason: `No masked ${ch === 'email' ? 'email' : 'phone'} on record.` };
	}
	const consent = consentForChannel(ch, consentByChannel);
	if (consent !== 'granted') {
		return { ok: false, reason: consent === 'unknown'
			? `Verified ${ch} consent is unavailable in the current lead API. Ask an administrator to confirm consent; action disabled.`
			: `Consent ${consent} for ${ch}. Action blocked.` };
	}
	return { ok: true };
}
