import { Outlet } from "react-router-dom";
import { AppSidebar } from "./AppSidebar";
import { AppHeader } from "./AppHeader";
import { AppFooter } from "./AppFooter";

export function AppLayout() {
  return (
    <div className="flex h-screen w-full overflow-hidden bg-dark-900">
      {/* Sidebar */}
      <AppSidebar />

      {/* Main Content Area */}
      <div className="flex flex-1 flex-col overflow-hidden">
        {/* Top Header */}
        <AppHeader />

        {/* Scrollable Page Content */}
        <main className="flex-1 overflow-y-auto p-6">
          <div className="mx-auto max-w-6xl pb-8">
            <Outlet />
          </div>
        </main>

        {/* Bottom Footer */}
        <AppFooter />
      </div>
    </div>
  );
}