import { BASE_ROUTE } from "./extension";

export type Route =
  | { page: "overview" }
  /** The list, with the detail panel beside it when `itemId` is set. */
  | { page: "items"; itemId?: string }
  | { page: "new-item" }
  | { page: "edit-item"; itemId: string }
  /** The list, with the detail panel beside it when `warehouseId` is set. */
  | { page: "warehouses"; warehouseId?: string }
  | { page: "new-warehouse" }
  | { page: "edit-warehouse"; warehouseId: string }
  | { page: "not-found" };

const ITEMS = `${BASE_ROUTE}/items`;
const WAREHOUSES = `${BASE_ROUTE}/warehouses`;

/** App paths of the extension's pages. Build every link with these. */
export const paths = {
  overview: BASE_ROUTE,
  items: ITEMS,
  newItem: `${ITEMS}/new`,
  item: (id: string) => `${ITEMS}/${encodeURIComponent(id)}`,
  editItem: (id: string) => `${ITEMS}/${encodeURIComponent(id)}/edit`,
  warehouses: WAREHOUSES,
  newWarehouse: `${WAREHOUSES}/new`,
  warehouse: (id: string) => `${WAREHOUSES}/${encodeURIComponent(id)}`,
  editWarehouse: (id: string) => `${WAREHOUSES}/${encodeURIComponent(id)}/edit`,
};

/** A record under a list: `{id}` or `{id}/edit`; `undefined` for any other path. */
function matchRecord(path: string, list: string) {
  if (!path.startsWith(`${list}/`)) return undefined;
  const [id, action, ...rest] = path.slice(list.length + 1).split("/");
  if (id && !action) return { id, edit: false };
  if (id && action === "edit" && rest.length === 0) return { id, edit: true };
  return undefined;
}

/** Which page the host's current pathname asks for. */
export function matchRoute(path: string): Route {
  const clean = path.replace(/\/+$/, "") || "/";
  if (clean === BASE_ROUTE) return { page: "overview" };
  if (clean === ITEMS) return { page: "items" };
  if (clean === paths.newItem) return { page: "new-item" };
  const item = matchRecord(clean, ITEMS);
  if (item) {
    return item.edit ? { page: "edit-item", itemId: item.id } : { page: "items", itemId: item.id };
  }
  if (clean === WAREHOUSES) return { page: "warehouses" };
  if (clean === paths.newWarehouse) return { page: "new-warehouse" };
  const warehouse = matchRecord(clean, WAREHOUSES);
  if (warehouse) {
    return warehouse.edit
      ? { page: "edit-warehouse", warehouseId: warehouse.id }
      : { page: "warehouses", warehouseId: warehouse.id };
  }
  return { page: "not-found" };
}
