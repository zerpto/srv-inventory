/**
 * What the item screens look up to fill selects and show names. Accounts, tax rates and the
 * tenant belong to other services, which may be missing or refuse the user: a failed lookup only
 * disables its field and never blocks a page or a save.
 */
import { useQuery } from "@tanstack/react-query";
import type { Account, TaxRate, Warehouse } from "@zerpto/sdk";
import { useMemo } from "react";
import { useHost } from "../host";
import { warehouseAccess } from "../permissions";
import { useApiQuery } from "./query";
import { queryApi, type ActionError } from "./result";
import { sdk } from "./sdk";
import { WAREHOUSES } from "./warehouses";

/** The API's largest page. */
const PER_PAGE = 100;

type Page<T> = { data: T[]; pagination?: { totalPages: number } };

/** Every page of a short list. */
async function allRows<T>(fetchPage: (page: number) => Promise<Page<T>>) {
  const rows: T[] = [];
  for (let page = 1, pages = 1; page <= pages; page += 1) {
    const result = await fetchPage(page);
    rows.push(...result.data);
    pages = result.pagination?.totalPages ?? 1;
  }
  return rows;
}

function useLookup<T extends { id: string }>(
  path: string,
  fetchPage: (page: number, signal: AbortSignal) => Promise<Page<T>>,
  enabled = true,
) {
  const query = useQuery<T[], ActionError>({
    queryKey: ["get", path, "all"],
    queryFn: ({ signal }) => allRows((page) => fetchPage(page, signal)),
    enabled,
    staleTime: 5 * 60_000,
  });
  const rows = useMemo(() => query.data ?? [], [query.data]);
  const byId = useMemo(() => new Map(rows.map((row) => [row.id, row])), [rows]);
  return {
    rows,
    byId,
    /** The list arrived. */
    ready: query.data !== undefined,
    /** It can't be had: refused, failed or not allowed. */
    unavailable: !enabled || (query.isError && query.data === undefined),
  };
}

/** GET /v1/inventory/warehouses, all of them. Not asked without the permission to view them. */
export function useWarehouseLookup() {
  const { permissions } = useHost();
  const { read } = warehouseAccess(permissions);
  const lookup = useLookup<Warehouse>(
    WAREHOUSES,
    (page, signal) =>
      queryApi(() => sdk.warehouses.listWarehouses({ perPage: PER_PAGE, page }, { signal })),
    read,
  );
  return { ...lookup, allowed: read };
}

/** GET /v1/accounting/accounts, the whole chart of accounts. */
export function useAccountLookup() {
  return useLookup<Account>("/v1/accounting/accounts", (page, signal) =>
    queryApi(() => sdk.accounts.listAccounts({ perPage: PER_PAGE, page }, { signal })),
  );
}

/** GET /v1/tax-rates */
export function useTaxRateLookup() {
  return useLookup<TaxRate>("/v1/tax-rates", (page, signal) =>
    queryApi(() => sdk.taxes.listTaxRates({ perPage: PER_PAGE, page }, { signal })),
  );
}

/** The tenant's base currency (GET /v1/iam/tenant); `undefined` until the tenant loads. */
export function useBaseCurrency() {
  const { data } = useApiQuery("/v1/iam/tenant", {}, () => sdk.tenants.getTenant(), {
    staleTime: 5 * 60_000,
  });
  return data?.baseCurrency;
}
