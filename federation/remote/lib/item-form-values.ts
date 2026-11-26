import type { Item, ItemInput, ItemUpdate, Money } from "@zerpto/sdk";
import { z } from "zod";
import type { Messages } from "../messages";
import { normalizeDecimal, toApiAmount, toApiDecimal } from "./decimal";

const text = z.string().trim();

export function createItemSchema(
  t: Messages["validation"],
  /** Whether a default warehouse must be chosen for these values. */
  requiresWarehouse: (value: { isStocked: boolean; type: Item["type"] }) => boolean,
) {
  /** Optional amount typed by a person: "1500000"; "1.500,50" is not accepted. */
  const amount = text.refine(
    (value) => value === "" || /^\d+(\.\d{1,2})?$/.test(normalizeDecimal(value)),
    t.amountInvalid,
  );
  return z
    .object({
      sku: text.min(1, t.skuRequired),
      name: text.min(1, t.nameRequired),
      description: text,
      type: z.enum(["goods", "service"]),
      unit: text,
      units: z.array(
        z.object({
          unit: text.min(1, t.unitRequired),
          // How many base units one of this unit holds: above zero, at most two decimals.
          factor: text.refine((value) => {
            const factor = normalizeDecimal(value);
            return /^\d+(\.\d{1,2})?$/.test(factor) && /[1-9]/.test(factor);
          }, t.factorInvalid),
          salesPrice: amount,
          purchasePrice: amount,
        }),
      ),
      salesPrice: amount,
      purchasePrice: amount,
      salesAccountId: z.string(),
      purchaseAccountId: z.string(),
      taxRateId: z.string(),
      isStocked: z.boolean(),
      defaultWarehouseId: z.string(),
    })
    .superRefine((value, ctx) => {
      // Stock has to be somewhere: a tracked item needs its default warehouse.
      if (
        value.type === "goods" &&
        value.isStocked &&
        !value.defaultWarehouseId &&
        requiresWarehouse(value)
      ) {
        ctx.addIssue({
          code: "custom",
          path: ["defaultWarehouseId"],
          message: t.warehouseRequired,
        });
      }
      // A unit's name differs from the base unit and from the item's other units.
      const seen = new Set([value.unit.trim().toLowerCase()].filter(Boolean));
      value.units.forEach((row, index) => {
        const name = row.unit.trim().toLowerCase();
        if (!name) return;
        if (seen.has(name))
          ctx.addIssue({
            code: "custom",
            path: ["units", index, "unit"],
            message: t.unitDuplicate,
          });
        seen.add(name);
      });
    });
}
export type ItemValues = z.infer<ReturnType<typeof createItemSchema>>;

export const emptyItem: ItemValues = {
  sku: "",
  name: "",
  description: "",
  type: "goods",
  unit: "",
  units: [],
  salesPrice: "",
  purchasePrice: "",
  salesAccountId: "",
  purchaseAccountId: "",
  taxRateId: "",
  isStocked: false,
  defaultWarehouseId: "",
};

export function itemToValues(item: Item): ItemValues {
  return {
    sku: item.sku,
    name: item.name,
    description: item.description ?? "",
    type: item.type,
    unit: item.unit ?? "",
    units: item.units.map((unit) => ({
      unit: unit.unit,
      factor: unit.factor,
      salesPrice: unit.salesPrice?.amount ?? "",
      purchasePrice: unit.purchasePrice?.amount ?? "",
    })),
    salesPrice: item.salesPrice?.amount ?? "",
    purchasePrice: item.purchasePrice?.amount ?? "",
    salesAccountId: item.salesAccountId ?? "",
    purchaseAccountId: item.purchaseAccountId ?? "",
    taxRateId: item.taxRateId ?? "",
    isStocked: item.isStocked ?? false,
    defaultWarehouseId: item.defaultWarehouseId ?? "",
  };
}

const money = (amount: string, currency: string): Money | undefined =>
  amount === "" ? undefined : { amount: toApiAmount(amount), currency };

export function itemToBody(v: ItemValues, currency: string): ItemInput {
  // Only goods can be stocked.
  const stocked = v.type === "goods" && v.isStocked;
  return {
    sku: v.sku.trim(),
    name: v.name.trim(),
    description: v.description.trim() || null,
    type: v.type,
    unit: v.unit.trim() || undefined,
    units: v.units.map((row) => ({
      unit: row.unit.trim(),
      factor: toApiDecimal(row.factor),
      salesPrice: money(row.salesPrice, currency),
      purchasePrice: money(row.purchasePrice, currency),
    })),
    salesPrice: money(v.salesPrice, currency),
    purchasePrice: money(v.purchasePrice, currency),
    salesAccountId: v.salesAccountId || null,
    purchaseAccountId: v.purchaseAccountId || null,
    taxRateId: v.taxRateId || null,
    isStocked: stocked,
    defaultWarehouseId: stocked ? v.defaultWarehouseId || null : null,
  };
}

/**
 * Only what differs from the item as it was opened, so an untouched field (the base unit, which
 * may be locked, or a value whose lookup failed) is never sent. `units` replaces the whole list
 * on the API, so a changed list is sent in full. A price left empty can't be cleared, only changed.
 */
export function itemToUpdate(v: ItemValues, original: Item, currency: string): ItemUpdate {
  const before = itemToBody(itemToValues(original), currency);
  const after = itemToBody(v, currency);
  const body: Record<string, unknown> = {};
  for (const key of Object.keys(after) as (keyof ItemInput)[]) {
    // Equal bodies serialize equally: both come from `itemToBody`, in the same order.
    if (JSON.stringify(after[key]) !== JSON.stringify(before[key])) body[key] = after[key];
  }
  // An item that is not stocked may still have a saved warehouse: don't send it back unchanged.
  if (body.defaultWarehouseId === (original.defaultWarehouseId ?? null)) {
    delete body.defaultWarehouseId;
  }
  return body as ItemUpdate;
}
