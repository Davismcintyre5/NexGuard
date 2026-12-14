import { useEffect, useState } from "react";
import { useSearchParams, Link } from "react-router-dom";
import { ShieldAlert, CheckCircle2, XCircle, Loader2 } from "lucide-react";
import { api } from "../api/axios";

export default function VerifyEmail() {
  const [searchParams] = useSearchParams();
  const token = searchParams.get("token");
  
  const [status, setStatus] = useState<"loading" | "success" | "error">("loading");
  const [message, setMessage] = useState("Verifying your email address...");

  useEffect(() => {
    if (!token) {
      setStatus("error");
      setMessage("No verification token found in the URL.");
      return;
    }

    const verify = async () => {
      try {
        const res = await api.post("/api/auth/verify", { token });
        setStatus("success");
        setMessage(res.data.message || "Email verified successfully. You can now log in.");
      } catch (err: any) {
        setStatus("error");
        setMessage(err.response?.data?.error || "Invalid or expired verification token.");
      }
    };

    verify();
  }, [token]);

  return (
    <div className="flex min-h-screen items-center justify-center bg-dark-900 p-4">
      <div className="w-full max-w-md rounded-2xl border border-dark-700 bg-dark-800 p-8 text-center shadow-2xl">
        
        {status === "loading" && (
          <>
            <Loader2 className="mx-auto h-16 w-16 animate-spin text-brand-500 mb-6" />
            <h2 className="text-xl font-bold text-white">Verifying...</h2>
          </>
        )}

        {status === "success" && (
          <>
            <CheckCircle2 className="mx-auto h-16 w-16 text-green-500 mb-6" />
            <h2 className="text-xl font-bold text-white mb-2">Email Verified!</h2>
            <p className="text-sm text-slate-400 mb-8">{message}</p>
            <Link to="/login" className="inline-block w-full rounded-lg bg-brand-600 px-4 py-2.5 text-sm font-medium text-white hover:bg-brand-700 transition-colors">
              Proceed to Login
            </Link>
          </>
        )}

        {status === "error" && (
          <>
            <XCircle className="mx-auto h-16 w-16 text-red-500 mb-6" />
            <h2 className="text-xl font-bold text-white mb-2">Verification Failed</h2>
            <p className="text-sm text-slate-400 mb-8">{message}</p>
            <Link to="/login" className="inline-block w-full rounded-lg border border-dark-600 px-4 py-2.5 text-sm font-medium text-slate-300 hover:bg-dark-700 transition-colors">
              Back to Login
            </Link>
          </>
        )}

      </div>
    </div>
  );
}