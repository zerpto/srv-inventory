/**
 * The SDK clients of these screens. Every request goes through the host's `apiFetch`, which adds
 * and renews the access token; this code never sees it.
 */
import {
  AccountsApi,
  Configuration,
  ProductItemsApi,
  RegionsApi,
  TaxAndCurrenciesApi,
  TenantsApi,
  WarehousesApi,
} from "@zerpto/sdk";
import type { ExtensionApiFetch } from "@zerpto/ui/extension";

let apiFetch: ExtensionApiFetch | undefined;

/** Called by `Routes` with the host's prop before anything is requested. */
export function setApiFetch(next: ExtensionApiFetch) {
  apiFetch = next;
}

const configuration = new Configuration({
  // The SDK then builds `/v1/...` paths, which is what `apiFetch` takes.
  basePath: "",
  fetchApi: (input, init) => {
    if (!apiFetch) throw new TypeError("The host's apiFetch is not set.");
    return apiFetch(String(input), init);
  },
});

export const sdk = {
  items: new ProductItemsApi(configuration),
  warehouses: new WarehousesApi(configuration),
  regions: new RegionsApi(configuration),
  // Lookups of the item screens, owned by other services.
  accounts: new AccountsApi(configuration),
  taxes: new TaxAndCurrenciesApi(configuration),
  tenants: new TenantsApi(configuration),
};
