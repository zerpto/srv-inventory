import { zodResolver } from "@hookform/resolvers/zod";
import { useQueryClient } from "@tanstack/react-query";
import {
  Alert,
  Button,
  PageContainer,
  PageFooter,
  PageHeader,
  Section,
  TextField,
} from "@zerpto/ui";
import { useMemo, useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { toast } from "sonner";
import { invalidateResource } from "../../api/query";
import { useErrorMessage } from "../../api/use-error-message";
import { createWarehouse, updateWarehouse, WAREHOUSES } from "../../api/warehouses";
import { useHost } from "../../host";
import { applyActionError, newIdempotencyKey, shouldRotateIdempotencyKey } from "../../lib/forms";
import { useBackTarget } from "../../lib/use-back-target";
import {
  createWarehouseSchema,
  warehouseToBody,
  warehouseToUpdate,
  type WarehouseValues,
} from "../../lib/warehouse-form-values";
import { paths } from "../../router";
import { AddressFields } from "../address-fields";

/** The fields of a new warehouse (no id) or of an existing one. */
export function WarehouseForm({
  warehouseId,
  initial,
}: {
  warehouseId?: string;
  initial: WarehouseValues;
}) {
  const { t: messages } = useHost();
  const t = messages.warehouses;
  const tc = messages.common;
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();
  const back = useBackTarget(paths.warehouses, warehouseId && paths.warehouse(warehouseId));
  const [key, setKey] = useState(newIdempotencyKey);
  const [formError, setFormError] = useState<string | null>(null);
  const schema = useMemo(() => createWarehouseSchema(messages.validation), [messages]);
  const {
    register,
    control,
    handleSubmit,
    setError,
    formState: { errors, isSubmitting, dirtyFields },
  } = useForm<WarehouseValues>({ resolver: zodResolver(schema), defaultValues: initial });

  async function onSubmit(values: WarehouseValues) {
    setFormError(null);
    const result = warehouseId
      ? await updateWarehouse(warehouseId, warehouseToUpdate(values, dirtyFields))
      : await createWarehouse(warehouseToBody(values), key);
    if (!result.ok) {
      if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
      // The only conflict of these two calls: the code is taken.
      if (result.status === 409) {
        setError(
          "code",
          { type: "server", message: messages.errors.codeTaken },
          { shouldFocus: true },
        );
        return;
      }
      setFormError(
        applyActionError(result, errorMessage(result), setError, { code: "code", name: "name" }),
      );
      return;
    }
    await invalidateResource(queryClient, WAREHOUSES);
    toast.success((warehouseId ? t.saved : t.created)(result.data.name));
    back.go();
  }

  return (
    <PageContainer>
      <form noValidate onSubmit={handleSubmit(onSubmit)}>
        <PageHeader title={warehouseId ? t.editTitle : t.createTitle} />
        {formError && <Alert>{formError}</Alert>}

        <Section.Wrapper>
          <Section title={t.details} subtitle={t.detailsBody}>
            <Section.Content>
              <div className="grid gap-3.5 sm:grid-cols-2">
                <TextField
                  label={t.code}
                  hint={warehouseId ? t.codeLocked : t.codeHint}
                  autoFocus={!warehouseId}
                  disabled={Boolean(warehouseId)}
                  error={errors.code?.message}
                  {...register("code")}
                />
                <TextField label={t.name} error={errors.name?.message} {...register("name")} />
              </div>
            </Section.Content>
          </Section>

          <Section title={t.address} subtitle={t.addressBody}>
            <Section.Content>
              <Controller
                name="address"
                control={control}
                render={({ field }) => (
                  <AddressFields
                    value={field.value}
                    onChange={field.onChange}
                    errors={{
                      country: errors.address?.country?.message,
                      province: errors.address?.province?.message,
                      district: errors.address?.district?.message,
                      subDistrict: errors.address?.subDistrict?.message,
                      village: errors.address?.village?.message,
                    }}
                  />
                )}
              />
            </Section.Content>
          </Section>
        </Section.Wrapper>

        <PageFooter>
          <Button variant="secondary" onClick={back.go} disabled={isSubmitting}>
            {tc.cancel}
          </Button>
          <Button type="submit" loading={isSubmitting}>
            {isSubmitting ? tc.saving : tc.save}
          </Button>
        </PageFooter>
      </form>
    </PageContainer>
  );
}
