import { useInfiniteQuery } from "@tanstack/react-query";
import type { Item, ItemInput, ItemUpdate } from "@zerpto/sdk";
import { useMemo } from "react";
import { useApiQuery } from "./query";
import { callApi, queryApi } from "./result";
import { sdk } from "./sdk";

export const ITEMS = "/v1/catalog/items";

const PER_PAGE = 25;

export type ItemFilters = {
  q?: string;
  status?: Item["status"];
  type?: Item["type"];
  isStocked?: boolean;
};

/** The matching items, one page at a time ("load more"). `rows` is every loaded page. */
export function useItemList(filters: ItemFilters) {
  const query = useInfiniteQuery({
    queryKey: ["get", ITEMS, { ...filters, perPage: PER_PAGE }, "infinite"],
    initialPageParam: 1,
    queryFn: ({ pageParam, signal }) =>
      queryApi(() =>
        sdk.items.listItems({ ...filters, perPage: PER_PAGE, page: pageParam }, { signal }),
      ),
    getNextPageParam: ({ pagination }) =>
      pagination && pagination.page < pagination.totalPages ? pagination.page + 1 : null,
  });
  const pages = query.data?.pages;
  const rows = useMemo<Item[]>(() => pages?.flatMap((page) => page.data) ?? [], [pages]);
  return { ...query, rows };
}

/** GET /v1/catalog/items/{id}; idle without an id. */
export function useItem(id: string | undefined) {
  return useApiQuery(`${ITEMS}/{id}`, { id: id ?? "" }, (request) => sdk.items.getItem(request), {
    enabled: Boolean(id),
  });
}

/** POST /v1/catalog/items */
export function createItem(body: ItemInput, key: string) {
  return callApi(() => sdk.items.createItem({ idempotencyKey: key, itemInput: body }));
}

/** PATCH /v1/catalog/items/{id}. Only the fields passed are changed. */
export function updateItem(id: string, body: ItemUpdate) {
  return callApi(() => sdk.items.updateItem({ id, itemUpdate: body }));
}

/** DELETE /v1/catalog/items/{id} (archives). */
export function archiveItem(id: string) {
  return callApi(() => sdk.items.archiveItem({ id }));
}
