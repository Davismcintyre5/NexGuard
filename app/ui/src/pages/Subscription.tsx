import { useSubscription } from "../hooks/useSubscription";
import { Badge } from "../components/ui/Badge";
import { Button } from "../components/ui/Button";

export default function Subscription() {
  const { subscription, loading } = useSubscription();

  if (loading) return <div>Loading...</div>;

  return (
    <div className="max-w-2xl mx-auto space-y-6">
      <div className="rounded-xl border border-dark-700 bg-dark-800 p-8 text-center">
        <h2 className="text-2xl font-bold text-white mb-2">Current Plan</h2>
        <Badge variant={subscription?.status === "active" ? "success" : subscription?.status === "expired" ? "danger" : "warning"}>
          {subscription?.status || "Unknown"}
        </Badge>
        
        {subscription?.status === "trialing" && (
          <p className="mt-4 text-slate-400">You have <strong>{subscription.days_remaining} days</strong> left in your free trial.</p>
        )}

        <div className="mt-8 flex justify-center gap-4">
          <Button size="lg" className="w-48">Upgrade to Pro</Button>
        </div>
      </div>
    </div>
  );
}