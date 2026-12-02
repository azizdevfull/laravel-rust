import { Link } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import type { Post } from '@/types/post';

export default function Show({ post }: { post: Post }) {
    return (
        <AppLayout title={post.title}>
            <p className="whitespace-pre-line">{post.body}</p>

            <div className="flex items-center gap-4">
                <Link href={`/posts/${post.id}/edit`} className="rounded-md border border-zinc-300 px-4 py-2 text-sm">
                    Edit
                </Link>
                <Link
                    href={`/posts/${post.id}`}
                    method="delete"
                    as="button"
                    onBefore={() => confirm('Delete this post?')}
                    className="rounded-md bg-red-600 px-4 py-2 text-sm font-medium text-white"
                >
                    Delete
                </Link>
            </div>
        </AppLayout>
    );
}
