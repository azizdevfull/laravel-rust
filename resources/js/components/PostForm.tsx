import { Form, Link } from '@inertiajs/react';

import type { Post } from '@/types/post';

interface Props {
    action: string;
    method: 'post' | 'put';
    post?: Post;
    submitLabel: string;
}

export default function PostForm({ action, method, post, submitLabel }: Props) {
    return (
        <Form action={action} method={method} className="flex flex-col gap-4">
            {({ errors, processing }) => (
                <>
                    <label className="flex flex-col gap-1">
                        <span className="text-sm font-medium">Title</span>
                        <input
                            type="text"
                            name="title"
                            defaultValue={post?.title}
                            className="rounded-md border border-zinc-300 bg-white px-3 py-2"
                        />
                        {errors.title && <span className="text-sm text-red-600">{errors.title}</span>}
                    </label>

                    <label className="flex flex-col gap-1">
                        <span className="text-sm font-medium">Body</span>
                        <textarea
                            name="body"
                            rows={8}
                            defaultValue={post?.body}
                            className="rounded-md border border-zinc-300 bg-white px-3 py-2"
                        />
                        {errors.body && <span className="text-sm text-red-600">{errors.body}</span>}
                    </label>

                    <div className="flex items-center gap-4">
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-md bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                        >
                            {submitLabel}
                        </button>
                        <Link href={post ? `/posts/${post.id}` : '/posts'} className="text-sm text-zinc-600">
                            Cancel
                        </Link>
                    </div>
                </>
            )}
        </Form>
    );
}
