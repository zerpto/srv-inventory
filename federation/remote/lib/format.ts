import type { Account, Money, TaxRate } from "@zerpto/sdk";
import { useCallback } from "react";
import { useHost } from "../host";
import { toApiDecimal } from "./decimal";

/** `Intl` formats a decimal string exactly; TypeScript's types only know numbers. */
const exact = (value: string) => value as unknown as number;

/** API money for display, e.g. "Rp 1.500.000". Whole amounts drop the decimals. */
export function useFormatMoney() {
  const { locale } = useHost();
  return useCallback(
    ({ amount, currency }: Money) =>
      new Intl.NumberFormat(locale, {
        style: "currency",
        currency,
        minimumFractionDigits: toApiDecimal(amount).includes(".") ? 2 : 0,
        maximumFractionDigits: 2,
      }).format(exact(amount)),
    [locale],
  );
}

/** A quantity such as a unit's factor, in the user's number format. */
export function useFormatQuantity() {
  const { locale } = useHost();
  return useCallback(
    (value: string) =>
      new Intl.NumberFormat(locale, { maximumFractionDigits: 6 }).format(exact(value)),
    [locale],
  );
}

export function accountLabel(account: Pick<Account, "code" | "name">) {
  return `${account.code} · ${account.name}`;
}

/** "PPN 11%" stays as is; a name without the rate gets it appended: "Service tax (5%)". */
export function taxLabel({ name, rate }: Pick<TaxRate, "name" | "rate">) {
  // The spec doesn't say whether 11% is `11` or `0.11`, so values below 1 are read as fractions.
  const value = Number(rate);
  const percent = Number((value > 0 && value < 1 ? value * 100 : value).toFixed(4));
  return name.includes(`${percent}%`) ? name : `${name} (${percent}%)`;
}

/** Combobox options from accounts: active, postable and of one of `types`. */
export function accountOptions(accounts: Account[], types: Account["type"][]) {
  return accounts
    .filter(
      (account) =>
        account.status === "active" && account.isPostable && types.includes(account.type),
    )
    .sort((a, b) => a.code.localeCompare(b.code, undefined, { numeric: true }))
    .map((account) => ({
      value: account.id,
      label: accountLabel(account),
      description: account.description ?? undefined,
    }));
}
