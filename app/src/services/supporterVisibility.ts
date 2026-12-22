export const SPONSOR_AD_INTERVAL_MS = 15 * 60 * 1_000;
export const SUPPORTER_VALUE_MOMENT_EVENT = 'telegram-drive-supporter-value-moment';

type SupporterValueMoment = 'upload_completed' | 'download_completed';
export type SupporterPromptTrigger = 'weekly' | 'ad_dismissed' | SupporterValueMoment;

interface SupporterVisibilityStatus {
  state: string;
  ad_free: boolean;
  recovery_code_saved?: boolean;
  checkout_pending?: boolean;
}

// Ads and supporter prompts are removed in this fork.
export function shouldShowSponsorContent(_status: SupporterVisibilityStatus): boolean {
  return false;
}

export function sponsorAdCooldownRemaining(
  _dismissedAt: number | null,
  _now = Date.now(),
): number {
  return Number.POSITIVE_INFINITY;
}

export function shouldOfferNewSupporterPurchase(_status: SupporterVisibilityStatus): boolean {
  return false;
}

export function announceSupporterValueMoment(_moment: SupporterValueMoment): void {}

export function shouldShowSupporterPrompt(
  _status: SupporterVisibilityStatus,
  _lastShownAt: number,
  _now = Date.now(),
): boolean {
  return false;
}
