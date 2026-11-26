import { useQueryClient } from "@tanstack/react-query";
import type { Warehouse } from "@zerpto/sdk";
import { ConfirmDialog } from "@zerpto/ui";
import { toast } from "sonner";
import { invalidateResource } from "../../api/query";
import { useErrorMessage } from "../../api/use-error-message";
import { archiveWarehouse, WAREHOUSES } from "../../api/warehouses";
import { useHost } from "../../host";

export function ArchiveWarehouseDialog({
  warehouse,
  onClose,
}: {
  warehouse: Warehouse | null;
  onClose: () => void;
}) {
  const t = useHost().t.warehouses;
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();

  return (
    <ConfirmDialog
      open={warehouse !== null}
      onClose={onClose}
      title={warehouse ? t.archiveTitle(warehouse.name) : ""}
      description={t.archiveBody}
      confirmLabel={t.archiveSubmit}
      onConfirm={async () => {
        if (!warehouse) return true;
        const result = await archiveWarehouse(warehouse.id);
        if (!result.ok) {
          toast.error(errorMessage(result));
          return false;
        }
        await invalidateResource(queryClient, WAREHOUSES);
        toast.success(t.archivedToast(warehouse.name));
        return true;
      }}
    />
  );
}
