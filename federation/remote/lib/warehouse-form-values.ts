import type { Warehouse, WarehouseInput, WarehouseUpdate } from "@zerpto/sdk";
import { z } from "zod";
import type { Messages } from "../messages";
import {
  addressFromApi,
  addressToBody,
  type AddressValue,
  emptyAddress,
  isAddressStarted,
  type PickedRegion,
} from "./address";

const text = z.string().trim();

/** The optional address section: once started it needs a country (and the depth that country asks for). */
function createAddressSchema(t: Messages["validation"]) {
  return z
    .object({
      regionId: z.string(),
      country: z.string(),
      province: z.string(),
      district: z.string(),
      subDistrict: z.string(),
      village: z.string(),
      postalCode: z.string(),
      line1: z.string(),
      line2: z.string(),
      picked: z.array(z.custom<PickedRegion>()),
      incompleteLevel: z.enum(["", "country", "province", "district", "subDistrict", "village"]),
    })
    .superRefine((address: AddressValue, ctx) => {
      if (!isAddressStarted(address)) return;
      if (!address.country.trim()) {
        ctx.addIssue({ code: "custom", path: ["country"], message: t.addressCountryRequired });
      }
      // The country asks for more depth and there are regions left to choose from.
      if (address.incompleteLevel) {
        ctx.addIssue({
          code: "custom",
          path: [address.incompleteLevel],
          message: t.addressPickLevel,
        });
      }
    });
}

export function createWarehouseSchema(t: Messages["validation"]) {
  return z.object({
    code: text.min(1, t.codeRequired),
    name: text.min(1, t.nameRequired),
    address: createAddressSchema(t),
  });
}
export type WarehouseValues = z.infer<ReturnType<typeof createWarehouseSchema>>;

export const emptyWarehouse: WarehouseValues = { code: "", name: "", address: emptyAddress };

export function warehouseToValues(warehouse: Warehouse): WarehouseValues {
  return { code: warehouse.code, name: warehouse.name, address: addressFromApi(warehouse.address) };
}

export function warehouseToBody(v: WarehouseValues): WarehouseInput {
  return { code: v.code, name: v.name, address: addressToBody(v.address) };
}

/** Only the sections the user changed (`dirty` is react-hook-form's `dirtyFields`). */
export function warehouseToUpdate(
  v: WarehouseValues,
  dirty: Partial<Record<keyof WarehouseValues, unknown>>,
): WarehouseUpdate {
  return {
    ...(dirty.name ? { name: v.name } : {}),
    ...(dirty.address ? { address: addressToBody(v.address) } : {}),
  };
}
