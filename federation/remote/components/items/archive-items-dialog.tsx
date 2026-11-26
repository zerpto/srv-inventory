import { useQueryClient } from "@tanstack/react-query";
import type { Item } from "@zerpto/sdk";
import { ConfirmDialog } from "@zerpto/ui";
import { toast } from "sonner";
import { archiveItem, ITEMS } from "../../api/items";
import { invalidateResource } from "../../api/query";
import { useErrorMessage } from "../../api/use-error-message";
import { useHost } from "../../host";

export function ArchiveItemsDialog({
  items,
  onClose,
  onDone,
}: {
  items: Item[] | null;
  onClose: () => void;
  onDone?: () => void;
}) {
  const { t: messages } = useHost();
  const t = messages.items;
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();
  const single = items?.length === 1 ? items[0] : null;

  return (
    <ConfirmDialog
      open={Boolean(items && items.length > 0)}
      onClose={onClose}
      title={single ? t.archiveTitle(single.name) : t.archiveBatchTitle(items?.length ?? 0)}
      description={single ? t.archiveBody : t.archiveBatchBody}
      confirmLabel={t.archiveSubmit}
      onConfirm={async () => {
        if (!items || items.length === 0) return true;
        for (const item of items) {
          const result = await archiveItem(item.id);
          if (!result.ok) {
            // The only conflict of this call: stock remains.
            const message =
              result.status === 409 ? messages.errors.itemHasStock : errorMessage(result);
            toast.error(single ? message : `${item.name}: ${message}`);
            // Earlier items of the batch are already archived.
            await invalidateResource(queryClient, ITEMS);
            return false;
          }
        }
        await invalidateResource(queryClient, ITEMS);
        toast.success(single ? t.archivedToast(single.name) : t.archivedBatch(items.length));
        onDone?.();
        return true;
      }}
    />
  );
}
