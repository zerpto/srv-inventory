import { useInfiniteQuery } from "@tanstack/react-query";
import type { Warehouse, WarehouseInput, WarehouseUpdate } from "@zerpto/sdk";
import { useMemo } from "react";
import { useApiQuery } from "./query";
import { callApi, queryApi } from "./result";
import { sdk } from "./sdk";

export const WAREHOUSES = "/v1/inventory/warehouses";

const PER_PAGE = 25;

/** The warehouses with `status`, one page at a time ("load more"). `rows` is every loaded page. */
export function useWarehouseList(status: Warehouse["status"]) {
  const query = useInfiniteQuery({
    queryKey: ["get", WAREHOUSES, { status, perPage: PER_PAGE }, "infinite"],
    initialPageParam: 1,
    queryFn: ({ pageParam, signal }) =>
      queryApi(() =>
        sdk.warehouses.listWarehouses({ status, perPage: PER_PAGE, page: pageParam }, { signal }),
      ),
    getNextPageParam: ({ pagination }) =>
      pagination && pagination.page < pagination.totalPages ? pagination.page + 1 : null,
  });
  const pages = query.data?.pages;
  const rows = useMemo<Warehouse[]>(() => pages?.flatMap((page) => page.data) ?? [], [pages]);
  return { ...query, rows };
}

/** GET /v1/inventory/warehouses/{id}; idle without an id. */
export function useWarehouse(id: string | undefined) {
  return useApiQuery(
    `${WAREHOUSES}/{id}`,
    { id: id ?? "" },
    (request) => sdk.warehouses.getWarehouse(request),
    { enabled: Boolean(id) },
  );
}

/** POST /v1/inventory/warehouses */
export function createWarehouse(body: WarehouseInput, key: string) {
  return callApi(() =>
    sdk.warehouses.createWarehouse({ idempotencyKey: key, warehouseInput: body }),
  );
}

/** PATCH /v1/inventory/warehouses/{id} */
export function updateWarehouse(id: string, body: WarehouseUpdate) {
  return callApi(() => sdk.warehouses.updateWarehouse({ id, warehouseUpdate: body }));
}

/** DELETE /v1/inventory/warehouses/{id} (archives). */
export function archiveWarehouse(id: string) {
  return callApi(() => sdk.warehouses.archiveWarehouse({ id }));
}
