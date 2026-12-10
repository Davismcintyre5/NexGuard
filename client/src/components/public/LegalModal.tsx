import Modal from '../ui/Modal';
export default function LegalModal({ open, title, content, onClose }: { open: boolean; title: string; content: string; onClose: () => void }) {
  return <Modal open={open} title={title} onClose={onClose}><p className="text-sm leading-6 text-slate-400">{content}</p></Modal>;
}
