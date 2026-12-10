export default function Spinner({ fullPage = false }: { fullPage?: boolean }) {
  return (
    <div className={fullPage ? 'grid min-h-screen place-items-center' : 'grid place-items-center p-6'}>
      <div className="h-8 w-8 animate-spin rounded-full border-2 border-cyan-400/20 border-t-cyan-400" />
    </div>
  );
}
