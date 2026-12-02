import PostForm from '@/components/PostForm';
import AppLayout from '@/layouts/AppLayout';
import type { Post } from '@/types/post';

export default function Edit({ post }: { post: Post }) {
    return (
        <AppLayout title="Edit post">
            <PostForm action={`/posts/${post.id}`} method="put" post={post} submitLabel="Save" />
        </AppLayout>
    );
}
