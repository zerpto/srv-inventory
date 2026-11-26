import type { Warehouse } from "@zerpto/sdk";
import { Badge } from "@zerpto/ui";
import { useHost } from "../../host";

/** Marks an archived warehouse; an active one shows nothing. */
export function ArchivedBadge({ status }: { status: Warehouse["status"] }) {
  const t = useHost().t.warehouses;
  return status === "archived" ? <Badge>{t.archived}</Badge> : null;
}
