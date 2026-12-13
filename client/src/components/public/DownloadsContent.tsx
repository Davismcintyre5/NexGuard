import { Download } from 'lucide-react';
import { useDownloads } from '../../hooks/useDownloads';
import Spinner from '../ui/Spinner';

export default function DownloadsContent() {
  const { downloads, loading, error, retry } = useDownloads();

  if (loading) return <Spinner />;

  if (error) {
    return (
      <div role="alert" className="mt-6 flex flex-wrap items-center gap-3 text-sm text-red-300">
        <span>Unable to load downloads: {error}</span>
        <button type="button" className="underline underline-offset-2" onClick={() => void retry()}>
          Try again
        </button>
      </div>
    );
  }

  if (downloads.length === 0) {
    return <p className="mt-6 text-sm text-slate-400">No downloads are currently available.</p>;
  }

  return (
    <div className="mt-6 grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
      {downloads.map(item => (
        <article key={item.id} className="card p-5">
          <p className="text-lg font-semibold">{item.name}</p>
          <p className="mt-1 text-sm capitalize text-slate-400">{item.type} · {item.version}</p>
          <p className="mt-3 text-sm text-slate-400">
            {[item.arch, item.size, item.minOS && `Requires ${item.minOS}`].filter(Boolean).join(' · ')}
          </p>
          {item.releaseNotes && <p className="mt-3 whitespace-pre-wrap text-sm text-slate-400">{item.releaseNotes}</p>}
          <a href={item.link} className="btn-secondary mt-5 w-full" target="_blank" rel="noreferrer">
            <Download size={17} /> Download
          </a>
        </article>
      ))}
    </div>
  );
}
