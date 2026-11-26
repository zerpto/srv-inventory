import { zodResolver } from "@hookform/resolvers/zod";
import { PlusIcon, TrashIcon } from "@heroicons/react/20/solid";
import { useQueryClient } from "@tanstack/react-query";
import type { Item } from "@zerpto/sdk";
import {
  Alert,
  Button,
  ComboboxField,
  PageContainer,
  PageFooter,
  PageHeader,
  RadioCards,
  Section,
  SelectField,
  SettingsSection,
  SwitchField,
  TextAreaField,
  TextField,
} from "@zerpto/ui";
import { useMemo, useState } from "react";
import { Controller, useFieldArray, useForm, useWatch } from "react-hook-form";
import { toast } from "sonner";
import { createItem, ITEMS, updateItem } from "../../api/items";
import {
  useAccountLookup,
  useBaseCurrency,
  useTaxRateLookup,
  useWarehouseLookup,
} from "../../api/lookups";
import { invalidateResource } from "../../api/query";
import { useErrorMessage } from "../../api/use-error-message";
import { useHost } from "../../host";
import { applyActionError, newIdempotencyKey, shouldRotateIdempotencyKey } from "../../lib/forms";
import { accountOptions, taxLabel } from "../../lib/format";
import {
  createItemSchema,
  emptyItem,
  itemToBody,
  itemToUpdate,
  itemToValues,
  type ItemValues,
} from "../../lib/item-form-values";
import { useBackTarget } from "../../lib/use-back-target";
import { paths } from "../../router";

/** `options`, plus the chosen id when the list doesn't have it (archived, or not loaded). */
function withChosen(
  options: { value: string; label: string; description?: string }[],
  chosen: string,
  label: string,
) {
  if (!chosen || options.some((option) => option.value === chosen)) return options;
  return [...options, { value: chosen, label }];
}

/** The fields of a new item (no `item`) or of an existing one. */
export function ItemForm({ item }: { item?: Item }) {
  const { t: messages } = useHost();
  const t = messages.items;
  const tc = messages.common;
  const errorMessage = useErrorMessage();
  const queryClient = useQueryClient();
  // The item as it was opened: what changed is measured against this, not against a refetch.
  const [original] = useState(item);
  const [initial] = useState(() => (original ? itemToValues(original) : emptyItem));
  const baseCurrency = useBaseCurrency();
  // Without the tenant, keep the currency the item is priced in.
  const currency =
    baseCurrency ?? original?.salesPrice?.currency ?? original?.purchasePrice?.currency ?? "IDR";
  const accounts = useAccountLookup();
  const taxRates = useTaxRateLookup();
  const warehouses = useWarehouseLookup();
  const back = useBackTarget(paths.items, original && paths.item(original.id));
  const [key, setKey] = useState(newIdempotencyKey);
  const [formError, setFormError] = useState<string | null>(null);
  const schema = useMemo(
    () =>
      createItemSchema(messages.validation, (values) => {
        // Not when there is no list to choose from.
        if (!warehouses.ready) return false;
        // Nor to save something else on an item that already is stocked without one.
        return !original || values.type !== original.type || !original.isStocked;
      }),
    [messages, warehouses.ready, original],
  );
  const {
    register,
    control,
    handleSubmit,
    setError,
    formState: { errors, isSubmitting },
  } = useForm<ItemValues>({ resolver: zodResolver(schema), defaultValues: initial });
  const {
    fields: unitFields,
    append: addUnit,
    remove: removeUnit,
  } = useFieldArray({ control, name: "units" });
  const baseUnit = useWatch({ control, name: "unit" });
  const type = useWatch({ control, name: "type" });
  const isStocked = useWatch({ control, name: "isStocked" });
  const salesAccountId = useWatch({ control, name: "salesAccountId" });
  const purchaseAccountId = useWatch({ control, name: "purchaseAccountId" });

  const noAccount = { value: "", label: t.noAccount };
  const missingAccount = accounts.ready || accounts.unavailable ? tc.unknown : "…";
  const salesAccounts = withChosen(
    [noAccount, ...accountOptions(accounts.rows, ["revenue"])],
    salesAccountId,
    missingAccount,
  );
  const purchaseAccounts = withChosen(
    [noAccount, ...accountOptions(accounts.rows, ["expense", "asset"])],
    purchaseAccountId,
    missingAccount,
  );
  // The service refuses every tax rate for now: only a saved one is shown, and it can be removed.
  const savedRate = initial.taxRateId;
  const savedTaxRate = taxRates.byId.get(savedRate);
  const taxOptions = withChosen(
    [{ value: "", label: t.noTax }],
    savedRate,
    savedTaxRate ? taxLabel(savedTaxRate) : tc.unknown,
  );
  const warehouseOptions = withChosen(
    warehouses.rows
      .filter((warehouse) => warehouse.status === "active")
      .map((warehouse) => ({
        value: warehouse.id,
        label: `${warehouse.code} · ${warehouse.name}`,
      })),
    initial.defaultWarehouseId,
    warehouses.byId.get(initial.defaultWarehouseId)?.name ?? tc.unknown,
  );

  async function onSubmit(values: ItemValues) {
    setFormError(null);
    const changes = original && itemToUpdate(values, original, currency);
    if (changes && Object.keys(changes).length === 0) {
      back.go();
      return;
    }
    const result =
      original && changes
        ? await updateItem(original.id, changes)
        : await createItem(itemToBody(values, currency), key);
    if (!result.ok) {
      if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
      // A conflict on a new or changed SKU: it is taken.
      if (result.status === 409 && (!changes || changes.sku !== undefined)) {
        setError(
          "sku",
          { type: "server", message: messages.errors.skuTaken },
          { shouldFocus: true },
        );
        return;
      }
      setFormError(
        applyActionError(result, errorMessage(result), setError, {
          sku: "sku",
          name: "name",
          description: "description",
          unit: "unit",
          sales_price: "salesPrice",
          purchase_price: "purchasePrice",
          // Without its field on screen, the message goes to the alert.
          default_warehouse_id:
            values.type === "goods" && values.isStocked ? "defaultWarehouseId" : undefined,
          tax_rate_id: "taxRateId",
          sales_account_id: "salesAccountId",
          purchase_account_id: "purchaseAccountId",
        }),
      );
      return;
    }
    await invalidateResource(queryClient, ITEMS);
    toast.success((original ? t.saved : t.created)(result.data.name));
    back.go();
  }

  return (
    <PageContainer>
      <form noValidate onSubmit={handleSubmit(onSubmit)}>
        <PageHeader title={original ? t.editTitle : t.createTitle} />
        {formError && <Alert>{formError}</Alert>}

        <Section.Wrapper>
          <Section>
            <Section.Content>
              <SettingsSection title={t.general} description={t.generalBody}>
                <Controller
                  name="type"
                  control={control}
                  render={({ field }) => (
                    <RadioCards
                      label={t.type}
                      value={field.value}
                      onChange={field.onChange}
                      options={[
                        { value: "goods", label: t.goods, description: t.goodsBody },
                        { value: "service", label: t.service, description: t.serviceBody },
                      ]}
                    />
                  )}
                />
                <div className="grid gap-3.5 sm:grid-cols-2">
                  <TextField
                    label={t.sku}
                    hint={t.skuHint}
                    autoFocus
                    error={errors.sku?.message}
                    {...register("sku")}
                  />
                  <TextField label={t.name} error={errors.name?.message} {...register("name")} />
                </div>
                <TextAreaField
                  label={t.descriptionLabel}
                  rows={2}
                  error={errors.description?.message}
                  {...register("description")}
                />
                <div className="sm:max-w-xs">
                  <TextField
                    label={t.unit}
                    placeholder={t.unitPlaceholder}
                    error={errors.unit?.message}
                    {...register("unit")}
                  />
                </div>
              </SettingsSection>
            </Section.Content>
          </Section>

          <Section>
            <Section.Content>
              <SettingsSection title={t.pricing} description={t.pricingBody}>
                <div className="grid gap-3.5 sm:grid-cols-2">
                  <TextField
                    label={t.salesPrice}
                    hint={t.priceIn(currency)}
                    inputMode="decimal"
                    error={errors.salesPrice?.message}
                    {...register("salesPrice")}
                  />
                  <TextField
                    label={t.purchasePrice}
                    hint={t.priceIn(currency)}
                    inputMode="decimal"
                    error={errors.purchasePrice?.message}
                    {...register("purchasePrice")}
                  />
                </div>
              </SettingsSection>
            </Section.Content>
          </Section>

          <Section>
            <Section.Content>
              <SettingsSection
                title={t.units}
                description={t.unitsBody(baseUnit || t.unitFallback)}
              >
                <div className="space-y-3">
                  {unitFields.map((field, index) => (
                    <div
                      key={field.id}
                      className="grid gap-3.5 rounded-xl bg-zinc-50 p-3 sm:grid-cols-2 lg:grid-cols-5 lg:items-start dark:bg-white/5"
                    >
                      <TextField
                        label={t.unitName}
                        placeholder={t.unitNamePlaceholder}
                        error={errors.units?.[index]?.unit?.message}
                        {...register(`units.${index}.unit`)}
                      />
                      <TextField
                        label={t.factor}
                        hint={t.factorHint(baseUnit || t.unitFallback)}
                        inputMode="decimal"
                        error={errors.units?.[index]?.factor?.message}
                        {...register(`units.${index}.factor`)}
                      />
                      <TextField
                        label={t.salesPrice}
                        hint={t.unitPriceHint}
                        inputMode="decimal"
                        error={errors.units?.[index]?.salesPrice?.message}
                        {...register(`units.${index}.salesPrice`)}
                      />
                      <TextField
                        label={t.purchasePrice}
                        hint={t.unitPriceHint}
                        inputMode="decimal"
                        error={errors.units?.[index]?.purchasePrice?.message}
                        {...register(`units.${index}.purchasePrice`)}
                      />
                      <div className="flex justify-end lg:mt-7">
                        <button
                          type="button"
                          aria-label={t.removeUnit}
                          onClick={() => removeUnit(index)}
                          className="focus-visible:outline-brand-600 rounded-md p-2 text-zinc-500 hover:bg-zinc-200/60 hover:text-red-600 focus-visible:outline-2 dark:hover:bg-white/10"
                        >
                          <TrashIcon aria-hidden="true" className="size-5" />
                        </button>
                      </div>
                    </div>
                  ))}
                  <Button
                    variant="secondary"
                    onClick={() =>
                      addUnit({ unit: "", factor: "", salesPrice: "", purchasePrice: "" })
                    }
                  >
                    <PlusIcon aria-hidden="true" className="size-5" />
                    {t.addUnit}
                  </Button>
                </div>
              </SettingsSection>
            </Section.Content>
          </Section>

          <Section>
            <Section.Content>
              <SettingsSection title={t.accounting} description={t.accountingBody}>
                <div className="grid gap-3.5 sm:grid-cols-2">
                  <Controller
                    name="salesAccountId"
                    control={control}
                    render={({ field }) => (
                      <ComboboxField
                        label={t.salesAccount}
                        hint={accounts.unavailable ? t.unavailableHint : t.accountHint}
                        disabled={accounts.unavailable}
                        loading={!accounts.ready && !accounts.unavailable}
                        value={field.value}
                        onChange={field.onChange}
                        options={salesAccounts}
                        emptyText={tc.noResults}
                        error={errors.salesAccountId?.message}
                      />
                    )}
                  />
                  <Controller
                    name="purchaseAccountId"
                    control={control}
                    render={({ field }) => (
                      <ComboboxField
                        label={t.purchaseAccount}
                        hint={accounts.unavailable ? t.unavailableHint : undefined}
                        disabled={accounts.unavailable}
                        loading={!accounts.ready && !accounts.unavailable}
                        value={field.value}
                        onChange={field.onChange}
                        options={purchaseAccounts}
                        emptyText={tc.noResults}
                        error={errors.purchaseAccountId?.message}
                      />
                    )}
                  />
                  <Controller
                    name="taxRateId"
                    control={control}
                    render={({ field }) => (
                      <SelectField
                        label={t.taxRate}
                        hint={t.taxNotYet}
                        disabled={!savedRate}
                        value={field.value}
                        onChange={field.onChange}
                        options={taxOptions}
                        error={errors.taxRateId?.message}
                      />
                    )}
                  />
                </div>
              </SettingsSection>
            </Section.Content>
          </Section>

          {type === "goods" && (
            <Section>
              <Section.Content>
                <SettingsSection title={t.inventory} description={t.inventoryBody}>
                  <Controller
                    name="isStocked"
                    control={control}
                    render={({ field }) => (
                      <SwitchField
                        label={t.isStocked}
                        description={t.isStockedBody}
                        checked={field.value}
                        onChange={field.onChange}
                      />
                    )}
                  />
                  {isStocked && (
                    <div className="sm:max-w-sm">
                      <Controller
                        name="defaultWarehouseId"
                        control={control}
                        render={({ field }) => (
                          <SelectField
                            label={t.defaultWarehouse}
                            hint={
                              !warehouses.allowed
                                ? t.noPermissionHint
                                : warehouses.unavailable
                                  ? t.unavailableHint
                                  : undefined
                            }
                            disabled={warehouses.unavailable}
                            value={field.value}
                            onChange={field.onChange}
                            options={warehouseOptions}
                            placeholder={t.defaultWarehousePlaceholder}
                            error={errors.defaultWarehouseId?.message}
                          />
                        )}
                      />
                    </div>
                  )}
                </SettingsSection>
              </Section.Content>
            </Section>
          )}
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
