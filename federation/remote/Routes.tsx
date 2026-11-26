import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { PageContainer } from "@zerpto/ui";
import type { ExtensionRoutesProps } from "@zerpto/ui/extension";
import { useEffect, useState } from "react";
import { Toaster } from "sonner";
import { setApiFetch } from "./api/sdk";
import { HostProvider } from "./host";
import { messages } from "./messages";
import { ItemFormPage } from "./pages/item-form-page";
import { ItemsPage } from "./pages/items-page";
import { NotFoundPage } from "./pages/not-found-page";
import { OverviewPage } from "./pages/overview-page";
import type { PageProps } from "./pages/page-props";
import { WarehouseFormPage } from "./pages/warehouse-form-page";
import { WarehousesPage } from "./pages/warehouses-page";
import { matchRoute } from "./router";
import "./styles.css";

/** One client per mount: the host remounts the extension when the workspace changes. */
function createQueryClient() {
  return new QueryClient({
    defaultOptions: {
      queries: {
        staleTime: 60_000,
        // Network and 5xx errors get one retry; a 4xx answer is final.
        retry: (failureCount, error) => {
          const status = (error as { status?: number } | null)?.status;
          return failureCount < 1 && (status === undefined || status >= 500);
        },
      },
    },
  });
}

/** Follows the host's `dark` class. */
function useDarkMode() {
  const [dark, setDark] = useState(() => document.documentElement.classList.contains("dark"));
  useEffect(() => {
    const root = document.documentElement;
    const observer = new MutationObserver(() => setDark(root.classList.contains("dark")));
    observer.observe(root, { attributes: true, attributeFilter: ["class"] });
    return () => observer.disconnect();
  }, []);
  return dark;
}

function Screen(props: PageProps) {
  const route = matchRoute(props.path);
  switch (route.page) {
    case "overview":
      return (
        <PageContainer>
          <OverviewPage {...props} />
        </PageContainer>
      );
    // One element for the list and for a record, so the list stays mounted between them.
    case "items":
      return <ItemsPage itemId={route.itemId} />;
    case "new-item":
      return <ItemFormPage key="new-item" />;
    case "edit-item":
      return <ItemFormPage key={route.itemId} itemId={route.itemId} />;
    // As above: the list stays mounted while a record opens.
    case "warehouses":
      return <WarehousesPage warehouseId={route.warehouseId} />;
    case "new-warehouse":
      return <WarehouseFormPage key="new" />;
    case "edit-warehouse":
      return <WarehouseFormPage key={route.warehouseId} warehouseId={route.warehouseId} />;
    default:
      return (
        <PageContainer>
          <NotFoundPage {...props} />
        </PageContainer>
      );
  }
}

/**
 * The module the host loads (`./Routes`). It runs inside the host's `UiProvider` and extension
 * scope, so it adds neither.
 */
export default function Routes(props: ExtensionRoutesProps) {
  setApiFetch(props.apiFetch);
  const [queryClient] = useState(createQueryClient);
  const dark = useDarkMode();
  const t = messages[props.locale];
  const { path, search, locale, permissions, navigate, Link } = props;

  return (
    <HostProvider value={{ path, search, locale, permissions, navigate, Link, t }}>
      <QueryClientProvider client={queryClient}>
        <Screen {...props} t={t} />
        <Toaster position="top-center" richColors closeButton theme={dark ? "dark" : "light"} />
      </QueryClientProvider>
    </HostProvider>
  );
}
