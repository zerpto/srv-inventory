import {
  ArchiveBoxIcon,
  BuildingStorefrontIcon,
  PencilSquareIcon,
  PlusIcon,
} from "@heroicons/react/24/outline";
import type { Warehouse } from "@zerpto/sdk";
import {
  type Column,
  DataTable,
  EmptyState,
  PageContainer,
  PageHeader,
  QueryError,
  RowMenu,
  Section,
  SegmentedControl,
  TextLink,
} from "@zerpto/ui";
import { useState } from "react";
import { useWarehouseList } from "../api/warehouses";
import { SidePanel, SidePanelLayout } from "../components/side-panel";
import { ArchiveWarehouseDialog } from "../components/warehouses/archive-warehouse-dialog";
import { ArchivedBadge } from "../components/warehouses/archived-badge";
import { WarehouseDetail } from "../components/warehouses/warehouse-detail";
import { useHost } from "../host";
import { useUrlParam } from "../lib/use-url-param";
import { warehouseAccess } from "../permissions";
import { paths } from "../router";

/**
 * `/inventory/warehouses` and `/inventory/warehouses/{id}`: the list, which stays mounted (scroll,
 * loaded rows) while the record opens in a panel beside it.
 */
export function WarehousesPage({ warehouseId }: { warehouseId?: string }) {
  const { permissions } = useHost();
  if (!warehouseAccess(permissions).read) {
    return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  }
  return (
    <SidePanelLayout
      panel={
        warehouseId && (
          <SidePanel key={warehouseId} closeHref={paths.warehouses}>
            <WarehouseDetail warehouseId={warehouseId} />
          </SidePanel>
        )
      }
    >
      <WarehouseList />
    </SidePanelLayout>
  );
}

/** /v1/inventory/warehouses: where stock is kept. */
function WarehouseList() {
  const { t: messages, path, search, permissions, navigate } = useHost();
  const t = messages.warehouses;
  const tc = messages.common;
  const { manage } = warehouseAccess(permissions);
  const [status, setStatus] = useUrlParam<Warehouse["status"]>("status", "active", [
    "active",
    "archived",
  ]);
  const [archiving, setArchiving] = useState<Warehouse | null>(null);
  const list = useWarehouseList(status);

  const columns: Column<Warehouse>[] = [
    {
      id: "name",
      header: t.name,
      cell: (warehouse) => (
        <div className="min-w-0">
          <TextLink
            // Opening a record keeps the list's filter in the URL.
            href={`${paths.warehouse(warehouse.id)}${search}`}
            // Re-opening the record that is already open would add a useless history entry.
            onClick={(event) => {
              if (path === paths.warehouse(warehouse.id)) event.preventDefault();
            }}
            className="block truncate text-left font-medium"
          >
            {warehouse.name}
          </TextLink>
          <p className="text-xs text-zinc-500 lg:hidden dark:text-zinc-400">{warehouse.code}</p>
        </div>
      ),
    },
    {
      id: "code",
      header: t.code,
      hideBelow: "lg",
      cell: (warehouse) => (
        <span className="text-zinc-600 dark:text-zinc-300">{warehouse.code}</span>
      ),
    },
    {
      id: "address",
      header: t.address,
      hideBelow: "md",
      cell: (warehouse) => (
        <span className="block max-w-md truncate text-zinc-600 dark:text-zinc-300">
          {[
            warehouse.address?.line1,
            warehouse.address?.subDistrict,
            warehouse.address?.district,
            warehouse.address?.province,
          ]
            .filter(Boolean)
            .join(", ") || "—"}
        </span>
      ),
    },
    {
      id: "status",
      header: tc.status,
      cell: (warehouse) => <ArchivedBadge status={warehouse.status} />,
    },
    {
      id: "actions",
      header: tc.actions,
      srOnly: true,
      align: "right",
      cell: (warehouse) => (
        <RowMenu
          items={[
            {
              label: tc.edit,
              icon: PencilSquareIcon,
              hidden: !manage,
              onClick: () => navigate(paths.editWarehouse(warehouse.id)),
            },
            {
              label: tc.archive,
              icon: ArchiveBoxIcon,
              tone: "danger",
              hidden: !manage || warehouse.status === "archived",
              onClick: () => setArchiving(warehouse),
            },
          ]}
        />
      ),
    },
  ];

  const createButton = manage ? (
    <TextLink href={paths.newWarehouse} variant="primary">
      <PlusIcon aria-hidden="true" className="size-5" />
      {t.create}
    </TextLink>
  ) : undefined;

  return (
    <PageContainer>
      <PageHeader title={t.title} description={t.description} actions={createButton} />
      <Section.Wrapper>
        <Section>
          <DataTable
            list={list}
            columns={columns}
            rowKey={(warehouse) => warehouse.id}
            // The row whose detail is open in the side panel.
            rowClassName={(warehouse) =>
              path === paths.warehouse(warehouse.id)
                ? "bg-brand-50/60 dark:bg-brand-500/10"
                : undefined
            }
            filtered={status !== "active"}
            filters={
              <SegmentedControl
                label={tc.status}
                size="sm"
                value={status}
                onChange={setStatus}
                options={[
                  { value: "active", label: t.active },
                  { value: "archived", label: t.archived },
                ]}
              />
            }
            empty={
              <EmptyState
                icon={BuildingStorefrontIcon}
                title={t.empty}
                description={t.emptyBody}
                action={createButton}
              />
            }
          />
        </Section>
      </Section.Wrapper>
      <ArchiveWarehouseDialog warehouse={archiving} onClose={() => setArchiving(null)} />
    </PageContainer>
  );
}
