import { Link } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import type { Post } from '@/types/post';

export default function Index({ posts }: { posts: Post[] }) {
    return (
        <AppLayout title="Posts">
            <Link
                href="/posts/create"
                className="self-start rounded-md bg-zinc-900 px-4 py-2 text-sm font-medium text-white"
            >
                New post
            </Link>

            {posts.length === 0 ? (
                <p className="text-zinc-500">No posts yet.</p>
            ) : (
                <ul className="flex flex-col divide-y divide-zinc-200 rounded-md border border-zinc-200 bg-white">
                    {posts.map((post) => (
                        <li key={post.id}>
                            <Link href={`/posts/${post.id}`} className="block px-4 py-3 hover:bg-zinc-50">
                                {post.title}
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
