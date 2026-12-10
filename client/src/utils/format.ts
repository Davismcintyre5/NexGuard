export function formatDate(value?: string | null) {
  if (!value) return 'N/A';
  return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' }).format(new Date(value));
}

export function formatRelative(value?: string | null) {
  if (!value) return '';
  const date = new Date(value);
  const diff = date.getTime() - Date.now();
  const days = Math.ceil(diff / 86_400_000);
  return days >= 0 ? `${days} day${days === 1 ? '' : 's'} remaining` : 'Expired';
}

export function formatPlanPrice(priceUsd: number, currency: 'USD' | 'KES', usdToKes: number) {
  if (currency === 'KES') {
    return `KSh ${Math.round(priceUsd * usdToKes).toLocaleString()}`;
  }
  return `$${priceUsd.toLocaleString(undefined, { maximumFractionDigits: 2 })} USD`;
}

export function formatUsdAndKes(priceUsd: number, usdToKes: number) {
  return `${formatPlanPrice(priceUsd, 'USD', usdToKes)} · ${formatPlanPrice(priceUsd, 'KES', usdToKes)}`;
}
