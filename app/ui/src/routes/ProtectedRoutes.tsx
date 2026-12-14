import { Navigate, Route, Routes } from "react-router-dom";
import { useAuth } from "../context/AuthContext";
import { AppLayout } from "../components/layout/AppLayout";
import Dashboard from "../pages/Dashboard";
import Antivirus from "../pages/Antivirus";
import Firewall from "../pages/Firewall";
import Vpn from "../pages/Vpn";
import Subscription from "../pages/Subscription";
import Account from "../pages/Account";
import Devices from "../pages/Devices";
import Legal from "../pages/Legal";
import NotFound from "../pages/NotFound";

export function ProtectedRoutes() {
  const { isAuthenticated } = useAuth();

  if (!isAuthenticated) {
    return <Navigate to="/login" replace />;
  }

  return (
    <Routes>
      <Route element={<AppLayout />}>
        <Route path="/" element={<Dashboard />} />
        <Route path="/dashboard" element={<Dashboard />} />
        <Route path="/antivirus" element={<Antivirus />} />
        <Route path="/firewall" element={<Firewall />} />
        <Route path="/vpn" element={<Vpn />} />
        <Route path="/devices" element={<Devices />} />
        <Route path="/subscription" element={<Subscription />} />
        <Route path="/legal" element={<Legal />} />
        <Route path="/account" element={<Account />} />
        <Route path="*" element={<NotFound />} />
      </Route>
    </Routes>
  );
}