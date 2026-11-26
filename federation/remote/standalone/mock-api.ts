import type { ExtensionApiFetch } from "@zerpto/ui/extension";

/**
 * Stands in for the platform API: items and warehouses kept in memory (lost on reload), a small
 * region tree, and a few accounts and a tenant for the item form. Everything else is answered
 * `404`. Add canned answers here with each new call.
 */

type Region = {
  id: string;
  parent_id: string | null;
  depth: number;
  level_label: string;
  code: string;
  name: string;
  postal_code: string | null;
  required_depth: number | null;
};

const region = (
  number: number,
  parent: number | null,
  depth: number,
  level_label: string,
  code: string,
  name: string,
  postal_code: string | null = null,
): Region => ({
  id: `reg-00000000-0000-7000-8000-00000000000${number}`,
  parent_id: parent === null ? null : `reg-00000000-0000-7000-8000-00000000000${parent}`,
  depth,
  level_label,
  code,
  name,
  postal_code,
  required_depth: depth === 1 && code === "ID" ? 4 : null,
});

const REGIONS: Region[] = [
  region(1, null, 1, "Country", "ID", "Indonesia"),
  region(2, 1, 2, "Province", "31", "DKI Jakarta"),
  region(3, 2, 3, "City / regency", "31.71", "Kota Administrasi Jakarta Pusat"),
  region(4, 3, 4, "District", "31.71.06", "Menteng", "10310"),
  region(5, null, 1, "Country", "SG", "Singapore"),
];

type Address = Record<string, string | null | undefined>;

type Warehouse = {
  id: string;
  code: string;
  name: string;
  address?: Address;
  status: "active" | "archived";
  created_at: string;
};

const warehouses: Warehouse[] = [
  {
    id: "whs-00000000-0000-7000-8000-000000000001",
    code: "WH-JKT-01",
    name: "Gudang Jakarta Pusat",
    address: {
      region_id: REGIONS[3].id,
      line1: "Jl. Kebon Sirih No. 10",
      line2: "Lantai 3",
      country: "ID",
      province: "DKI Jakarta",
      district: "Kota Administrasi Jakarta Pusat",
      sub_district: "Menteng",
      village: null,
      postal_code: "10310",
    },
    status: "active",
    created_at: "2026-10-18T03:21:45Z",
  },
  {
    id: "whs-00000000-0000-7000-8000-000000000002",
    code: "WH-SG-01",
    name: "Gudang Singapura",
    address: { region_id: null, line1: "1 Raffles Place", country: "SG", postal_code: "048616" },
    status: "archived",
    created_at: "2026-08-02T09:10:00Z",
  },
];

type Money = { amount: string; currency: string };

type Item = {
  id: string;
  sku: string;
  name: string;
  description?: string | null;
  type: "goods" | "service";
  unit?: string;
  units: { unit: string; factor: string; sales_price?: Money; purchase_price?: Money }[];
  is_stocked?: boolean;
  default_warehouse_id?: string | null;
  sales_price?: Money;
  purchase_price?: Money;
  sales_account_id?: string | null;
  purchase_account_id?: string | null;
  tax_rate_id?: string | null;
  status: "active" | "archived";
  created_at: string;
};

const idr = (amount: string): Money => ({ amount, currency: "IDR" });

const account = (number: number, code: string, name: string, type: string) => ({
  id: `acc-00000000-0000-7000-8000-00000000000${number}`,
  code,
  name,
  type,
  is_postable: true,
  normal_balance: type === "revenue" ? "credit" : "debit",
  status: "active",
});

const ACCOUNTS = [
  account(1, "1-1400", "Persediaan Barang", "asset"),
  account(2, "4-1000", "Penjualan", "revenue"),
  account(3, "5-1000", "Pembelian", "expense"),
];

const items: Item[] = [
  {
    id: "itm-00000000-0000-7000-8000-000000000001",
    sku: "KRT-A4-80",
    name: "Kertas A4 80 gsm",
    description: "Kertas fotokopi putih ukuran A4, 500 lembar per rim.",
    type: "goods",
    unit: "rim",
    units: [{ unit: "box", factor: "5", sales_price: idr("320000.00") }],
    is_stocked: true,
    default_warehouse_id: warehouses[0].id,
    sales_price: idr("65000.00"),
    purchase_price: idr("52000.00"),
    sales_account_id: ACCOUNTS[1].id,
    purchase_account_id: ACCOUNTS[0].id,
    status: "active",
    created_at: "2026-09-02T08:10:00Z",
  },
  {
    id: "itm-00000000-0000-7000-8000-000000000002",
    sku: "JSA-INSTAL",
    name: "Jasa instalasi",
    type: "service",
    unit: "hour",
    units: [],
    is_stocked: false,
    sales_price: idr("150000.00"),
    status: "active",
    created_at: "2026-09-10T02:00:00Z",
  },
];

const json = (status: number, body: unknown) =>
  new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });

const ok = (data: unknown, status = 200) => json(status, { data, meta: {} });

const fail = (status: number, message: string) =>
  json(status, { error: { message, request_id: "mock" } });

function page<T>(rows: T[], params: URLSearchParams) {
  const perPage = Number(params.get("per_page")) || 25;
  const number = Number(params.get("page")) || 1;
  return json(200, {
    data: rows.slice((number - 1) * perPage, number * perPage),
    meta: {
      pagination: {
        page: number,
        per_page: perPage,
        total_items: rows.length,
        total_pages: Math.ceil(rows.length / perPage),
        self: "",
        first: null,
        prev: null,
        next: null,
        last: null,
      },
    },
  });
}

function regionBody(found: Region): object {
  const parent = REGIONS.find((other) => other.id === found.parent_id);
  return {
    ...found,
    has_children: REGIONS.some((other) => other.parent_id === found.id),
    parent: parent ? regionBody(parent) : null,
  };
}

/** What the service does with a saved address: fill the region fields from the picked region. */
function fillAddress(input: Address): Address {
  const filled: Address = { ...input };
  const levels = ["country", "province", "district", "sub_district", "village"];
  let current = REGIONS.find((other) => other.id === input.region_id);
  while (current) {
    filled[levels[current.depth - 1]] = current.depth === 1 ? current.code : current.name;
    filled.postal_code = filled.postal_code || current.postal_code;
    current = REGIONS.find((other) => other.id === current?.parent_id);
  }
  return filled;
}

export const mockApiFetch: ExtensionApiFetch = async (path, init) => {
  const url = new URL(path, window.location.origin);
  const method = init?.method ?? "GET";
  const body = typeof init?.body === "string" ? JSON.parse(init.body) : {};
  // `/v1/{area}/{resource}/{id}`
  const [, , resource, id] = url.pathname.split("/").filter(Boolean).map(decodeURIComponent);

  if (url.pathname.startsWith("/v1/ref/") && resource === "regions") {
    if (id) {
      const found = REGIONS.find((other) => other.id === id);
      return found ? ok(regionBody(found)) : fail(404, "No such region.");
    }
    const parent = url.searchParams.get("parent_id");
    const q = url.searchParams.get("q")?.toLowerCase() ?? "";
    const rows = REGIONS.filter(
      (other) => other.parent_id === parent && other.name.toLowerCase().includes(q),
    );
    return page(rows.map(regionBody), url.searchParams);
  }

  if (url.pathname === "/v1/iam/tenant" && method === "GET") {
    return ok({
      id: "ten-00000000-0000-7000-8000-000000000001",
      name: "PT Contoh",
      base_currency: "IDR",
      timezone: "Asia/Jakarta",
      completeness: "complex",
    });
  }

  if (url.pathname === "/v1/accounting/accounts" && method === "GET") {
    return page(ACCOUNTS, url.searchParams);
  }

  // No tax rates: the service refuses them for now.
  if (url.pathname === "/v1/tax-rates" && method === "GET") {
    return page([], url.searchParams);
  }

  if (url.pathname.startsWith("/v1/catalog/") && resource === "items") {
    const sku = typeof body.sku === "string" ? body.sku.trim() : undefined;
    const refusal = () => {
      if (items.some((item) => item.sku === sku && item.id !== id)) {
        return fail(409, "Another item in this tenant already uses this SKU.");
      }
      if (body.tax_rate_id) {
        return json(422, {
          error: {
            message: "This tax rate does not exist.",
            request_id: "mock",
            details: [{ field: "tax_rate_id", message: "This tax rate does not exist." }],
          },
        });
      }
    };
    if (!id) {
      if (method === "GET") {
        const status = url.searchParams.get("status");
        const type = url.searchParams.get("type");
        const stocked = url.searchParams.get("is_stocked");
        const q = url.searchParams.get("q")?.toLowerCase() ?? "";
        const rows = items
          .filter(
            (item) =>
              (!status || item.status === status) &&
              (!type || item.type === type) &&
              (!stocked || String(item.is_stocked ?? false) === stocked) &&
              `${item.sku} ${item.name}`.toLowerCase().includes(q),
          )
          .sort((a, b) => a.sku.localeCompare(b.sku));
        return page(rows, url.searchParams);
      }
      if (method === "POST") {
        const refused = refusal();
        if (refused) return refused;
        const created: Item = {
          unit: "pcs",
          units: [],
          ...body,
          id: `itm-${crypto.randomUUID()}`,
          status: "active",
          created_at: new Date().toISOString(),
        };
        items.push(created);
        return ok(created, 201);
      }
    }
    const found = items.find((item) => item.id === id);
    if (!found) return fail(404, "No such item.");
    if (method === "GET") return ok(found);
    if (method === "PATCH") {
      const refused = refusal();
      if (refused) return refused;
      Object.assign(found, body);
      return ok(found);
    }
    if (method === "DELETE") {
      found.status = "archived";
      return new Response(null, { status: 204 });
    }
  }

  if (url.pathname.startsWith("/v1/inventory/") && resource === "warehouses") {
    if (!id) {
      if (method === "GET") {
        const status = url.searchParams.get("status");
        const rows = warehouses
          .filter((warehouse) => !status || warehouse.status === status)
          .sort((a, b) => a.code.localeCompare(b.code));
        return page(rows, url.searchParams);
      }
      if (method === "POST") {
        const code = String(body.code).trim();
        if (warehouses.some((warehouse) => warehouse.code === code)) {
          return fail(409, "Another warehouse in this tenant already uses this code.");
        }
        const created: Warehouse = {
          id: `whs-${crypto.randomUUID()}`,
          code,
          name: String(body.name).trim(),
          address: body.address ? fillAddress(body.address) : undefined,
          status: "active",
          created_at: new Date().toISOString(),
        };
        warehouses.push(created);
        return ok(created, 201);
      }
    }
    const found = warehouses.find((warehouse) => warehouse.id === id);
    if (!found) return fail(404, "No such warehouse.");
    if (method === "GET") return ok(found);
    if (method === "PATCH") {
      if (body.name) found.name = String(body.name).trim();
      if (body.address) found.address = fillAddress(body.address);
      return ok(found);
    }
    if (method === "DELETE") {
      found.status = "archived";
      return new Response(null, { status: 204 });
    }
  }

  return fail(404, "Not mocked");
};
