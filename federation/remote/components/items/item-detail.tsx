import { ArchiveBoxIcon, PencilSquareIcon } from "@heroicons/react/20/solid";
import { Badge, Button, Card, QueryError, TextLink } from "@zerpto/ui";
import { useState } from "react";
import { useItem } from "../../api/items";
import { useAccountLookup, useTaxRateLookup, useWarehouseLookup } from "../../api/lookups";
import { useHost } from "../../host";
import { accountLabel, taxLabel, useFormatMoney, useFormatQuantity } from "../../lib/format";
import { itemAccess } from "../../permissions";
import { paths } from "../../router";
import { ArchiveItemsDialog } from "./archive-items-dialog";
import { ArchivedBadge } from "./archived-badge";

/** One item, read-only, in the side panel. Editing is a separate action. */
export function ItemDetail({ itemId }: { itemId: string }) {
  const { t: messages, permissions } = useHost();
  const t = messages.items;
  const tc = messages.common;
  const { manage } = itemAccess(permissions);
  const formatMoney = useFormatMoney();
  const formatQuantity = useFormatQuantity();
  const query = useItem(itemId);
  const accounts = useAccountLookup();
  const taxRates = useTaxRateLookup();
  const warehouses = useWarehouseLookup();
  const [archiving, setArchiving] = useState(false);

  if (query.isPending) {
    return (
      <div
        aria-busy="true"
        className="h-96 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5"
      />
    );
  }
  if (query.isError) {
    return (
      <Card>
        <QueryError error={query.error} onRetry={() => query.refetch()} />
      </Card>
    );
  }

  const item = query.data;

  /** The name behind a saved id: "—" when unset, "Unknown" when the lookup can't tell. */
  function named<T extends { id: string }>(
    id: string | null | undefined,
    lookup: { byId: Map<string, T>; ready: boolean; unavailable: boolean },
    label: (record: T) => string,
  ) {
    if (!id) return undefined;
    const record = lookup.byId.get(id);
    if (record) return label(record);
    if (!lookup.ready && !lookup.unavailable) return "…";
    return <span className="text-zinc-400">{tc.unknown}</span>;
  }

  return (
    <div className="space-y-4">
      <div className="space-y-3">
        <div>
          <div className="flex flex-wrap items-center gap-3">
            <h1 className="text-lg font-semibold tracking-tight text-zinc-900 dark:text-white">
              {item.name}
            </h1>
            <ArchivedBadge status={item.status} />
            <Badge>{t[item.type]}</Badge>
            {item.isStocked && <Badge tone="brand">{t.stocked}</Badge>}
          </div>
          <p className="mt-1 text-sm text-zinc-600 dark:text-zinc-400">{item.sku}</p>
        </div>
        {manage && (
          <div className="flex flex-wrap gap-3">
            <TextLink href={`${paths.editItem(itemId)}?from=detail`} variant="secondary">
              <PencilSquareIcon aria-hidden="true" className="size-5" />
              {tc.edit}
            </TextLink>
            {item.status !== "archived" && (
              <Button variant="secondary" onClick={() => setArchiving(true)}>
                <ArchiveBoxIcon aria-hidden="true" className="size-5" />
                {tc.archive}
              </Button>
            )}
          </div>
        )}
      </div>

      <div className="divide-y divide-zinc-200 dark:divide-white/10">
        <Block title={t.general}>
          <Field label={t.unit}>{item.unit}</Field>
          <Field label={t.descriptionLabel}>{item.description}</Field>
        </Block>

        <Block title={t.pricing}>
          <Field label={t.salesPrice}>{item.salesPrice && formatMoney(item.salesPrice)}</Field>
          <Field label={t.purchasePrice}>
            {item.purchasePrice && formatMoney(item.purchasePrice)}
          </Field>
        </Block>

        <Block title={t.accounting}>
          <Field label={t.salesAccount}>{named(item.salesAccountId, accounts, accountLabel)}</Field>
          <Field label={t.purchaseAccount}>
            {named(item.purchaseAccountId, accounts, accountLabel)}
          </Field>
          <Field label={t.taxRate}>{named(item.taxRateId, taxRates, taxLabel)}</Field>
        </Block>

        {item.type === "goods" && (
          <Block title={t.inventory}>
            <Field label={t.isStocked}>{item.isStocked ? t.stocked : t.notStocked}</Field>
            <Field label={t.defaultWarehouse}>
              {named(item.defaultWarehouseId, warehouses, (warehouse) => warehouse.name)}
            </Field>
          </Block>
        )}

        {item.units.length > 0 && (
          <div className="py-4">
            <h2 className="text-sm font-semibold text-zinc-900 dark:text-white">{t.units}</h2>
            <div className="mt-4 overflow-x-auto">
              <table className="min-w-full text-sm">
                <thead className="text-left text-xs text-zinc-500 dark:text-zinc-400">
                  <tr>
                    <th scope="col" className="py-2 pr-4 font-medium">
                      {t.unitName}
                    </th>
                    <th scope="col" className="px-4 py-2 text-right font-medium">
                      {t.factor}
                    </th>
                    <th scope="col" className="px-4 py-2 text-right font-medium">
                      {t.salesPrice}
                    </th>
                    <th scope="col" className="py-2 pl-4 text-right font-medium">
                      {t.purchasePrice}
                    </th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-zinc-200 dark:divide-white/10">
                  {item.units.map((unit) => (
                    <tr key={unit.unit}>
                      <td className="py-2.5 pr-4 font-medium text-zinc-900 dark:text-white">
                        {unit.unit}
                      </td>
                      <td className="px-4 py-2.5 text-right text-zinc-600 tabular-nums dark:text-zinc-300">
                        {formatQuantity(unit.factor)} {item.unit}
                      </td>
                      <td className="px-4 py-2.5 text-right text-zinc-600 tabular-nums dark:text-zinc-300">
                        {unit.salesPrice ? formatMoney(unit.salesPrice) : "—"}
                      </td>
                      <td className="py-2.5 pl-4 text-right text-zinc-600 tabular-nums dark:text-zinc-300">
                        {unit.purchasePrice ? formatMoney(unit.purchasePrice) : "—"}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        )}
      </div>

      <ArchiveItemsDialog items={archiving ? [item] : null} onClose={() => setArchiving(false)} />
    </div>
  );
}

function Block({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="py-4">
      <h2 className="text-sm font-semibold text-zinc-900 dark:text-white">{title}</h2>
      <dl className="mt-3 grid gap-y-4 text-sm">{children}</dl>
    </section>
  );
}

function Field({ label, children }: { label: string; children?: React.ReactNode }) {
  return (
    <div>
      <dt className="text-xs text-zinc-500 dark:text-zinc-400">{label}</dt>
      <dd className="mt-0.5 font-medium text-zinc-900 dark:text-white">{children || "—"}</dd>
    </div>
  );
}
