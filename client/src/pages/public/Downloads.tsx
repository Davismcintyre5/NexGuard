import DownloadsContent from '../../components/public/DownloadsContent';

export default function Downloads() {
  return (
    <section className="mx-auto max-w-7xl px-4 py-16 sm:px-5">
      <h1 className="text-3xl font-bold">Downloads</h1>
      <p className="mt-3 max-w-2xl text-slate-400">
        Download the latest NexGuard client for your platform.
      </p>
      <DownloadsContent />
    </section>
  );
}
