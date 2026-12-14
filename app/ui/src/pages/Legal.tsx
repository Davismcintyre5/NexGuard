import { useState, useEffect } from "react";
import { getLegalDocuments } from "../api/public/legal";
import { Spinner } from "../components/ui/Spinner";

export default function Legal() {
  const [docs, setDocs] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);
  const [activeTab, setActiveTab] = useState(0);

  useEffect(() => {
    getLegalDocuments()
      .then((data) => {
        setDocs(data || []);
      })
      .catch((err) => console.error("Failed to load legal docs", err))
      .finally(() => setLoading(false));
  }, []);

  if (loading) return <Spinner size="lg" />;

  if (docs.length === 0) {
    return <p className="text-slate-400">No legal documents available.</p>;
  }

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-lg font-semibold text-white">Legal</h2>
        <p className="text-sm text-slate-400">Review our terms and policies.</p>
      </div>

      {/* Tabs for each document */}
      <div className="flex gap-2 border-b border-dark-700 pb-2">
        {docs.map((doc, index) => (
          <button
            key={doc.slug}
            onClick={() => setActiveTab(index)}
            className={`px-4 py-2 text-sm font-medium rounded-t-lg transition-colors ${
              activeTab === index
                ? "bg-dark-800 text-white border-b-2 border-brand-500"
                : "text-slate-400 hover:text-white hover:bg-dark-800/50"
            }`}
          >
            {doc.title}
          </button>
        ))}
      </div>

      {/* Content */}
      <div className="rounded-xl border border-dark-700 bg-dark-800 p-6">
        <div className="mb-4 flex items-center justify-between">
          <h3 className="text-xl font-bold text-white">{docs[activeTab].title}</h3>
          <span className="text-xs text-slate-500">Version {docs[activeTab].version}</span>
        </div>
        <div
          className="prose prose-invert prose-sm max-w-none text-slate-300"
          dangerouslySetInnerHTML={{ __html: docs[activeTab].content }}
        />
      </div>
    </div>
  );
}