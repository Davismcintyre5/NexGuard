import { Routes, Route } from 'react-router-dom';
import PublicLayout from '../components/layout/public/PublicLayout';
import Landing from '../pages/public/Landing';
import Login from '../pages/public/Login';
import Signup from '../pages/public/Signup';
import ForgotPassword from '../pages/public/ForgotPassword';
import ResetPassword from '../pages/public/ResetPassword';
import VerifyEmail from '../pages/public/VerifyEmail';
import Legal from '../pages/public/Legal';
import Downloads from '../pages/public/Downloads';
import NotFound from '../pages/public/NotFound';

export default function PublicRoutes() {
  return (
    <Routes>
      <Route element={<PublicLayout />}>
        <Route index element={<Landing />} />
        <Route path="login" element={<Login />} />
        <Route path="signup" element={<Signup />} />
        <Route path="forgot-password" element={<ForgotPassword />} />
        <Route path="reset-password" element={<ResetPassword />} />
        <Route path="verify-email" element={<VerifyEmail />} />
        <Route path="legal/:type" element={<Legal />} />
        <Route path="downloads" element={<Downloads />} />
      </Route>
      <Route path="*" element={<NotFound />} />
    </Routes>
  );
}
