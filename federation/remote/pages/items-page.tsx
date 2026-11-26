import { ArchiveBoxIcon, CubeIcon, PencilSquareIcon, PlusIcon } from "@heroicons/react/24/outline";
import type { Item } from "@zerpto/sdk";
import {
  Badge,
  Button,
  CheckboxField,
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
import { useItemList } from "../api/items";
import { useTaxRateLookup } from "../api/lookups";
import { ArchiveItemsDialog } from "../components/items/archive-items-dialog";
import { ArchivedBadge } from "../components/items/archived-badge";
import { ItemDetail } from "../components/items/item-detail";
import { SidePanel, SidePanelLayout } from "../components/side-panel";
import { useHost } from "../host";
import { useFormatMoney } from "../lib/format";
import { useDebouncedValue } from "../lib/use-debounced-value";
import { itemAccess } from "../permissions";
import { paths } from "../router";

/**
 * `/inventory/items` and `/inventory/items/{id}`: the list, which stays mounted (scroll, search,
 * loaded rows) while the record opens in a panel beside it.
 */
export function ItemsPage({ itemId }: { itemId?: string }) {
  const { permissions } = useHost();
  if (!itemAccess(permissions).read) {
    return <QueryError error={{ status: 403 }} onRetry={() => {}} />;
  }
  return (
    <SidePanelLayout
      panel={
        itemId && (
          <SidePanel key={itemId} closeHref={paths.items}>
            <ItemDetail itemId={itemId} />
          </SidePanel>
        )
      }
    >
      <ItemList />
    </SidePanelLayout>
  );
}

type StatusFilter = Item["status"] | "all";

/** /v1/catalog/items: list, search, create, edit, archive. */
function ItemList() {
  const { t: messages, path, search: query, permissions, navigate } = useHost();
  const t = messages.items;
  const tc = messages.common;
  const { manage } = itemAccess(permissions);
  const formatMoney = useFormatMoney();
  const taxRates = useTaxRateLookup();
  const [search, setSearch] = useState("");
  const [status, setStatus] = useState<StatusFilter>("active");
  const q = useDebouncedValue(search.trim());
  const [type, setType] = useState<Item["type"] | "all">("all");
  const [stockedOnly, setStockedOnly] = useState(false);
  const [archiving, setArchiving] = useState<{ items: Item[]; clear?: () => void } | null>(null);

  const list = useItemList({
    ...(q && { q }),
    ...(status !== "all" && { status }),
    ...(type !== "all" && { type }),
    ...(stockedOnly && { isStocked: true }),
  });

  const columns: Column<Item>[] = [
    {
      id: "name",
      header: t.name,
      cell: (item) => (
        <div className="min-w-0">
          <TextLink
            // Opening a record keeps the query string.
            href={`${paths.item(item.id)}${query}`}
            // Re-opening the record that is already open would add a useless history entry.
            onClick={(event) => {
              if (path === paths.item(item.id)) event.preventDefault();
            }}
            className="flex items-center gap-2 text-left font-medium"
          >
            {item.name}
            <ArchivedBadge status={item.status} />
          </TextLink>
          <p className="text-xs text-zinc-500 dark:text-zinc-400">{item.sku}</p>
        </div>
      ),
    },
    {
      id: "type",
      header: t.type,
      hideBelow: "md",
      cell: (item) => (
        <span className="flex items-center gap-2">
          <Badge>{t[item.type]}</Badge>
          {item.isStocked && <Badge tone="brand">{t.stocked}</Badge>}
        </span>
      ),
    },
    {
      id: "sales",
      header: t.salesPrice,
      align: "right",
      cell: (item) => (item.salesPrice ? formatMoney(item.salesPrice) : "—"),
    },
    {
      id: "purchase",
      header: t.purchasePrice,
      align: "right",
      hideBelow: "sm",
      cell: (item) => (item.purchasePrice ? formatMoney(item.purchasePrice) : "—"),
    },
    {
      id: "tax",
      header: t.taxRate,
      hideBelow: "lg",
      cell: (item) => {
        const rate = item.taxRateId ? taxRates.byId.get(item.taxRateId) : undefined;
        return <span className="text-zinc-600 dark:text-zinc-300">{rate?.name ?? "—"}</span>;
      },
    },
    {
      id: "actions",
      header: tc.actions,
      srOnly: true,
      align: "right",
      cell: (item) => (
        <RowMenu
          items={[
            {
              label: tc.edit,
              icon: PencilSquareIcon,
              hidden: !manage,
              onClick: () => navigate(paths.editItem(item.id)),
            },
            {
              label: tc.archive,
              icon: ArchiveBoxIcon,
              tone: "danger",
              hidden: !manage || item.status === "archived",
              onClick: () => setArchiving({ items: [item] }),
            },
          ]}
        />
      ),
    },
  ];

  const createButton = manage ? (
    <TextLink href={paths.newItem} variant="primary">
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
            rowKey={(item) => item.id}
            // The row whose detail is open in the side panel.
            rowClassName={(item) =>
              path === paths.item(item.id) ? "bg-brand-50/60 dark:bg-brand-500/10" : undefined
            }
            filtered={Boolean(q) || status !== "active" || type !== "all" || stockedOnly}
            isSearchable
            searchValue={search}
            onSearchChange={setSearch}
            searchPlaceholder={t.searchPlaceholder}
            searchLabel={tc.search}
            canSelect={(item) => item.status !== "archived"}
            bulkAction={
              manage
                ? (selectedRows, clear) => (
                    <Button
                      variant="secondary"
                      size="sm"
                      onClick={() => setArchiving({ items: selectedRows, clear })}
                    >
                      <ArchiveBoxIcon aria-hidden="true" className="size-4" />
                      {tc.archive}
                    </Button>
                  )
                : undefined
            }
            filters={
              <>
                <SegmentedControl
                  label={tc.status}
                  size="sm"
                  value={status}
                  onChange={setStatus}
                  options={[
                    { value: "active", label: t.active },
                    { value: "archived", label: t.archived },
                    { value: "all", label: t.all },
                  ]}
                />
                <SegmentedControl
                  label={t.type}
                  size="sm"
                  value={type}
                  onChange={setType}
                  options={[
                    { value: "all", label: t.all },
                    { value: "goods", label: t.goods },
                    { value: "service", label: t.service },
                  ]}
                />
                <CheckboxField
                  checked={stockedOnly}
                  onChange={setStockedOnly}
                  label={t.stockedOnly}
                />
              </>
            }
            empty={
              <EmptyState
                icon={CubeIcon}
                title={t.empty}
                description={t.emptyBody}
                action={createButton}
              />
            }
          />
        </Section>
      </Section.Wrapper>
      <ArchiveItemsDialog
        items={archiving?.items ?? null}
        onClose={() => setArchiving(null)}
        onDone={() => archiving?.clear?.()}
      />
    </PageContainer>
  );
}
