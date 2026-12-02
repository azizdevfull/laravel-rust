import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

export default function AppLayout({ title, children }: { title: string; children: ReactNode }) {
    const { toast } = usePage().flash;

    return (
        <div className="min-h-screen bg-zinc-50 text-zinc-900">
            <header className="border-b border-zinc-200 bg-white">
                <nav className="mx-auto flex max-w-3xl items-center gap-6 px-4 py-4">
                    <Link href="/" className="font-semibold">
                        Laravel
                    </Link>
                    <Link href="/posts" className="text-sm text-zinc-600 hover:text-zinc-900">
                        Posts
                    </Link>
                </nav>
            </header>

            <main className="mx-auto flex max-w-3xl flex-col gap-6 px-4 py-8">
                {typeof toast === 'string' && (
                    <p className="rounded-md border border-green-200 bg-green-50 px-4 py-3 text-sm text-green-800">
                        {toast}
                    </p>
                )}

                <h1 className="text-2xl font-semibold">{title}</h1>

                {children}
            </main>
        </div>
    );
}
