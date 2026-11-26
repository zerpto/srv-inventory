import { PageContainer, QueryError, Section } from "@zerpto/ui";
import { useItem } from "../api/items";
import { ItemForm } from "../components/items/item-form";
import { useHost } from "../host";
import { itemAccess } from "../permissions";

/** Create (no id) or edit an item on its own page. */
export function ItemFormPage({ itemId }: { itemId?: string }) {
  const { permissions } = useHost();
  const { manage } = itemAccess(permissions);
  const existing = useItem(manage ? itemId : undefined);

  if (!manage) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  if (itemId && existing.isPending) {
    return (
      <div
        aria-busy="true"
        className="h-96 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
      />
    );
  }
  if (itemId && existing.isError) {
    return (
      <PageContainer>
        <Section>
          <QueryError error={existing.error} onRetry={() => existing.refetch()} />
        </Section>
      </PageContainer>
    );
  }
  return <ItemForm item={itemId ? existing.data : undefined} />;
}
