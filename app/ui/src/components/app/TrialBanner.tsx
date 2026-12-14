import { useSubscription } from "../../hooks/useSubscription";
import { AlertCircle } from "lucide-react";
import { Link } from "react-router-dom";

export function TrialBanner() {
  const { subscription } = useSubscription();

  if (!subscription || subscription.status !== "trialing") {
    return null;
  }

  const daysLabel = `${subscription.days_remaining} trial ${
    subscription.days_remaining === 1 ? "day" : "days"
  } remaining`;

  return (
    <div className="mb-6 flex items-center justify-between rounded-lg border border-yellow-500/20 bg-yellow-500/10 p-4">
      <div className="flex items-center gap-3">
        <AlertCircle className="h-5 w-5 text-yellow-500" />
        <p className="text-sm text-yellow-200">
          <strong>{daysLabel}</strong>
        </p>
      </div>
      <Link to="/subscription" className="rounded-md bg-yellow-500 px-3 py-1.5 text-xs font-semibold text-black hover:bg-yellow-400">
        Upgrade Now
      </Link>
    </div>
  );
}