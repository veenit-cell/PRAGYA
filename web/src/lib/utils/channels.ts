import type { Channel, ConsentByChannel, ConsentStatus } from '#lib/types.ts';

export function consentForChannel(ch: Channel, consentByChannel: ConsentByChannel): ConsentStatus {
	if (ch === 'walk_in') return 'granted';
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
	if (consent === 'withdrawn') {
		return { ok: false, reason: `Consent withdrawn for ${ch}. Outbound dispatch blocked.` };
	}
	return { ok: true };
}
