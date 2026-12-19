import { HashRouter, Routes, Route } from "react-router-dom";
import { PublicRoutes } from "./PublicRoutes";
import { ProtectedRoutes } from "./ProtectedRoutes";

export function AppRoutes() {
  return (
    <HashRouter>
      <Routes>
        {/* Public Routes */}
        {PublicRoutes().props.children}

        {/* Protected Routes */}
        <Route path="/*" element={<ProtectedRoutes />} />
      </Routes>
    </HashRouter>
  );
}