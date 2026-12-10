import { Link, useParams } from 'react-router-dom';
import { usePublicAppConfig } from '../../context/PublicAppContext';

export default function Legal() {
  const { type } = useParams();
  const { config, loading, error, retry } = usePublicAppConfig();
  const document = config?.legal.find(item => item.slug === type);

  if (loading) return <p className="mx-auto max-w-3xl px-5 py-16 text-slate-400">Loading legal document...</p>;
  if (error) {
    return (
      <p role="alert" className="mx-auto max-w-3xl px-5 py-16 text-red-300">
        Unable to load legal documents: {error}{' '}
        <button type="button" className="underline underline-offset-2" onClick={() => void retry()}>Try again</button>
      </p>
    );
  }
  if (!document) {
    return (
      <article className="mx-auto max-w-3xl px-5 py-16">
        <h1 className="page-title">Document unavailable</h1>
        <p className="mt-4 text-slate-400">This document is not currently published.</p>
        <Link className="mt-5 inline-block text-cyan-300" to="/">Return home</Link>
      </article>
    );
  }

  return (
    <article className="mx-auto max-w-3xl px-5 py-16">
      <h1 className="page-title">{document.title}</h1>
      <p className="mt-2 text-sm text-slate-500">Version {document.version}</p>
      <div className="mt-6 whitespace-pre-wrap leading-7 text-slate-400">{document.content}</div>
    </article>
  );
}
