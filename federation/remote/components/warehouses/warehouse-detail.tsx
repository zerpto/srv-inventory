import { ArchiveBoxIcon, PencilSquareIcon } from "@heroicons/react/20/solid";
import {
  Button,
  DetailMeta,
  detailStyles,
  PageContainer,
  QueryError,
  Section,
  TextLink,
} from "@zerpto/ui";
import { useState } from "react";
import { useWarehouse } from "../../api/warehouses";
import { useHost } from "../../host";
import { addressLines } from "../../lib/address";
import { warehouseAccess } from "../../permissions";
import { paths } from "../../router";
import { ArchiveWarehouseDialog } from "./archive-warehouse-dialog";
import { ArchivedBadge } from "./archived-badge";

/** One warehouse, read-only, in the side panel. Editing is a separate action. */
export function WarehouseDetail({ warehouseId }: { warehouseId: string }) {
  const { t, permissions } = useHost();
  const { manage } = warehouseAccess(permissions);
  const query = useWarehouse(warehouseId);
  const [archiving, setArchiving] = useState(false);

  if (query.isPending) {
    return (
      <div
        aria-busy="true"
        className="h-64 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
      />
    );
  }
  if (query.isError) {
    return (
      <PageContainer>
        <Section>
          <QueryError error={query.error} onRetry={() => query.refetch()} />
        </Section>
      </PageContainer>
    );
  }

  const warehouse = query.data;
  const lines = addressLines(warehouse.address);

  return (
    <PageContainer>
      <Section.Wrapper>
        <Section>
          <Section.Content className="space-y-3">
            <h1 className={detailStyles.title}>{warehouse.name}</h1>
            <div className="flex flex-wrap items-center gap-3">
              <ArchivedBadge status={warehouse.status} />
              {manage && (
                <TextLink
                  href={`${paths.editWarehouse(warehouseId)}?from=detail`}
                  variant="secondary"
                >
                  <PencilSquareIcon aria-hidden="true" className="size-5" />
                  {t.common.edit}
                </TextLink>
              )}
              {manage && warehouse.status !== "archived" && (
                <Button variant="secondary" onClick={() => setArchiving(true)}>
                  <ArchiveBoxIcon aria-hidden="true" className="size-5" />
                  {t.common.archive}
                </Button>
              )}
            </div>
          </Section.Content>
        </Section>
        <Section>
          <dl className={`${detailStyles.grid} grid-cols-1`}>
            <DetailMeta label={t.warehouses.code}>{warehouse.code}</DetailMeta>
            <DetailMeta label={t.warehouses.address}>
              {lines.length > 0
                ? lines.map((line) => (
                    <span key={line} className="block">
                      {line}
                    </span>
                  ))
                : "—"}
            </DetailMeta>
          </dl>
        </Section>
      </Section.Wrapper>
      <ArchiveWarehouseDialog
        warehouse={archiving ? warehouse : null}
        onClose={() => setArchiving(false)}
      />
    </PageContainer>
  );
}
