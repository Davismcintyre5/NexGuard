import { Navigate, Outlet, Routes, Route } from 'react-router-dom';
import { useAuth } from '../context/AuthContext';
import AppLayout from '../components/layout/app/AppLayout';
import Dashboard from '../pages/app/Dashboard';
import Subscription from '../pages/app/Subscription';
import ApiKeys from '../pages/app/ApiKeys';
import Devices from '../pages/app/Devices';
import Downloads from '../pages/app/Downloads';
import Account from '../pages/app/Account';
import CheckoutReturn from '../pages/app/CheckoutReturn';
import Threats from '../pages/app/Threats';
import DeveloperSupport from '../pages/app/DeveloperSupport';
import Spinner from '../components/ui/Spinner';
import NotFound from '../pages/public/NotFound';

function Guard() {
  const { user, loading } = useAuth();
  if (loading) return <Spinner fullPage />;
  return user ? <Outlet /> : <Navigate to="/login" replace />;
}

export default function ProtectedRoutes() {
  return (
    <Routes>
      <Route element={<Guard />}>
        <Route element={<AppLayout />}>
          <Route index element={<Dashboard />} />
          <Route path="dashboard" element={<Dashboard />} />
          <Route path="subscription" element={<Subscription />} />
          <Route path="keys" element={<ApiKeys />} />
          <Route path="devices" element={<Devices />} />
          <Route path="threats" element={<Threats />} />
          <Route path="developer-support" element={<DeveloperSupport />} />
          <Route path="downloads" element={<Downloads />} />
          <Route path="account" element={<Account />} />
          <Route path="checkout" element={<CheckoutReturn />} />
          <Route path="*" element={<NotFound />} />
        </Route>
      </Route>
    </Routes>
  );
}
