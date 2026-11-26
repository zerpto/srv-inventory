import type { Item } from "@zerpto/sdk";
import { Badge } from "@zerpto/ui";
import { useHost } from "../../host";

/** Marks an archived item; an active one shows nothing. */
export function ArchivedBadge({ status }: { status: Item["status"] }) {
  const t = useHost().t.items;
  return status === "archived" ? <Badge>{t.archived}</Badge> : null;
}
