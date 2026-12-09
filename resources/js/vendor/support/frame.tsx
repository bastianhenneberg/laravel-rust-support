import type { ReactNode } from 'react';
import { Badge } from '@/components/ui/badge';

export function Frame({ children }: { children: ReactNode }) {
    return (
        <section>
            <Badge>support</Badge>
            {children}
        </section>
    );
}
