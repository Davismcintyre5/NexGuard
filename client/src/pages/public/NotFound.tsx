import { Link } from 'react-router-dom';
export default function NotFound() { return <main className="grid min-h-screen place-items-center px-5 text-center"><div><p className="text-cyan-400">404</p><h1 className="mt-2 text-4xl font-bold">Page not found</h1><Link to="/" className="btn-primary mt-6">Back home</Link></div></main>; }
