import { EXTENSION_KEY } from "./extension";

/** The permissions `manifest.yaml` declares. */
export const permissionKeys = [
  "items.read",
  "items.manage",
  "warehouses.read",
  "warehouses.manage",
  "stock.read",
  "adjustments.read",
  "adjustments.manage",
  "transfers.read",
  "transfers.manage",
  "settings.read",
  "settings.manage",
  "reports.read",
].map((permission) => `zerpto.${EXTENSION_KEY}.${permission}`);

/**
 * What the user may do with a resource, from the `permissions` the host passes. For showing and
 * hiding controls only; the API enforces access. `.manage` also reads.
 */
function resourceAccess(permissions: readonly string[], resource: "items" | "warehouses") {
  const manage = permissions.includes(`zerpto.${EXTENSION_KEY}.${resource}.manage`);
  return {
    manage,
    read: manage || permissions.includes(`zerpto.${EXTENSION_KEY}.${resource}.read`),
  };
}

export function itemAccess(permissions: readonly string[]) {
  return resourceAccess(permissions, "items");
}

export function warehouseAccess(permissions: readonly string[]) {
  return resourceAccess(permissions, "warehouses");
}
