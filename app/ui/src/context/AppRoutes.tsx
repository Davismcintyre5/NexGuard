import { HashRouter, Routes, Route } from "react-router-dom";
import { PublicRoutes } from "../routes/PublicRoutes";
import { ProtectedRoutes } from "../routes/ProtectedRoutes";

export function AppRoutes() {
  return (
    <HashRouter
      future={{
        v7_startTransition: true,
        v7_relativeSplatPath: true,
      }}
    >
      <Routes>
        {/* Public Routes */}
        {PublicRoutes().props.children}

        {/* Protected Routes */}
        <Route path="/*" element={<ProtectedRoutes />} />
      </Routes>
    </HashRouter>
  );
}