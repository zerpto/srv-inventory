/** Money and quantities stay decimal strings: they are reshaped as text, never as floats. */

/** Trims, and reads a decimal comma as a point. */
export const normalizeDecimal = (value: string) => value.trim().replace(",", ".");

function parts(value: string) {
  const [whole = "", fraction = ""] = normalizeDecimal(value).split(".");
  return {
    whole: whole.replace(/^0+(?=\d)/, "") || "0",
    fraction: fraction.replace(/0+$/, ""),
  };
}

/** A money amount as the API takes it, with at least two decimals: "1500" is "1500.00". */
export function toApiAmount(value: string) {
  const { whole, fraction } = parts(value);
  return `${whole}.${fraction.padEnd(2, "0")}`;
}

/** A plain decimal without needless zeros: "12.50" is "12.5". */
export function toApiDecimal(value: string) {
  const { whole, fraction } = parts(value);
  return fraction ? `${whole}.${fraction}` : whole;
}
