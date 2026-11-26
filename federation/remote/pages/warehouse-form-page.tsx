import { PageContainer, QueryError, Section } from "@zerpto/ui";
import { useWarehouse } from "../api/warehouses";
import { WarehouseForm } from "../components/warehouses/warehouse-form";
import { useHost } from "../host";
import { emptyWarehouse, warehouseToValues } from "../lib/warehouse-form-values";
import { warehouseAccess } from "../permissions";

/** Create (no id) or edit a warehouse on its own page. */
export function WarehouseFormPage({ warehouseId }: { warehouseId?: string }) {
  const { permissions } = useHost();
  const { manage } = warehouseAccess(permissions);
  const existing = useWarehouse(manage ? warehouseId : undefined);

  if (!manage) return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  if (warehouseId && existing.isPending) {
    return (
      <div
        aria-busy="true"
        className="h-80 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
      />
    );
  }
  if (warehouseId && existing.isError) {
    return (
      <PageContainer>
        <Section>
          <QueryError error={existing.error} onRetry={() => existing.refetch()} />
        </Section>
      </PageContainer>
    );
  }
  return (
    <WarehouseForm
      warehouseId={warehouseId}
      initial={existing.data ? warehouseToValues(existing.data) : emptyWarehouse}
    />
  );
}
