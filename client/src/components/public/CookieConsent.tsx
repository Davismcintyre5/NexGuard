import { useState } from 'react';
export default function CookieConsent() {
  const [visible, setVisible] = useState(!localStorage.getItem('nexguard.cookies'));
  if (!visible) return null;
  return <div className="fixed bottom-5 left-5 z-40 max-w-sm rounded-xl border border-white/10 bg-slate-900 p-4 text-sm shadow-2xl"><p className="text-slate-300">We use essential storage to keep you signed in and remember preferences.</p><button className="btn-primary mt-3 px-3 py-2" onClick={() => { localStorage.setItem('nexguard.cookies','accepted'); setVisible(false); }}>Accept</button></div>;
}
