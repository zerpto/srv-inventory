import { CubeIcon } from "@heroicons/react/24/outline";
import { buttonStyles, EmptyState, PageHeader, Section } from "@zerpto/ui";
import { itemAccess, warehouseAccess } from "../permissions";
import { paths } from "../router";
import type { PageProps } from "./page-props";

/** Placeholder until the stock screens exist. */
export function OverviewPage({ t, permissions, Link }: PageProps) {
  return (
    <>
      <PageHeader title={t.title} description={t.description} />
      <Section>
        <EmptyState
          icon={CubeIcon}
          title={t.emptyTitle}
          description={t.emptyBody}
          action={
            <div className="flex flex-wrap justify-center gap-3">
              {itemAccess(permissions).read && (
                <Link href={paths.items} className={buttonStyles("secondary")}>
                  {t.openItems}
                </Link>
              )}
              {warehouseAccess(permissions).read && (
                <Link href={paths.warehouses} className={buttonStyles("secondary")}>
                  {t.openWarehouses}
                </Link>
              )}
            </div>
          }
        />
      </Section>
    </>
  );
}
