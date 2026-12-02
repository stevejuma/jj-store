<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { expect, userEvent, waitFor, within } from "storybook/test";
  import StorePasskeySettings from "../../../web/src/lib/ui/store-settings/StorePasskeySettings.svelte";
  import type { PasskeyManagement } from "../../../web/src/lib/controller/passkey-management.js";
  import type { PasskeySummary } from "../../../web/src/lib/api/passkeys.js";

  function manager(): PasskeyManagement {
    let passkeys: PasskeySummary[] = [];
    return {
      clientSupported: true,
      async list() {
        return [...passkeys];
      },
      async register(label) {
        const passkey = {
          id: "12".repeat(32),
          label,
          created_at: 1_796_169_600,
        };
        passkeys = [passkey];
        return passkey;
      },
      async revoke(id) {
        passkeys = passkeys.filter((passkey) => passkey.id !== id);
        return [...passkeys];
      },
    };
  }

  const { Story } = defineMeta({
    title: "JJ Store/Settings/Passkeys",
    component: StorePasskeySettings,
    tags: ["visual-pending", "component"],
    parameters: {
      jjStoreStory: {
        kind: "component",
        subject: "web/src/lib/ui/store-settings/StorePasskeySettings.svelte",
      },
    },
  });
</script>

<Story
  name="Add and remove passkey"
  args={{ management: manager() }}
  play={async ({ canvasElement }) => {
    const canvas = within(canvasElement);
    const name = await canvas.findByRole("textbox", { name: "Passkey name" });
    await userEvent.type(name, "MacBook Touch ID");
    await userEvent.click(canvas.getByRole("button", { name: "Add passkey" }));
    await waitFor(() =>
      expect(canvas.getByText("MacBook Touch ID")).toBeVisible(),
    );
    const row = canvas.getByText("MacBook Touch ID").closest("li"),
      list = row?.closest("ul"),
      fields = name.closest(".store-passkeys__form-fields");
    await expect(row).not.toBeNull();
    await expect(list).not.toBeNull();
    await expect(fields).not.toBeNull();
    await expect(
      parseFloat(getComputedStyle(row!).paddingInlineStart),
    ).toBeGreaterThanOrEqual(12);
    await expect(
      parseFloat(getComputedStyle(fields!).paddingInlineStart),
    ).toBeGreaterThanOrEqual(12);
    await expect(getComputedStyle(list!).borderTopWidth).toBe("0px");
    await expect(getComputedStyle(row!).borderTopWidth).toBe("0px");
    await expect(row!.querySelector(".store-settings-icon")).not.toBeNull();
    await userEvent.click(
      canvas.getByRole("button", { name: "Remove MacBook Touch ID" }),
    );
    await waitFor(() =>
      expect(canvas.getByText("No passkeys are registered yet.")).toBeVisible(),
    );
  }}
/>

<Story
  name="Load failure uses a toast"
  args={{
    management: {
      clientSupported: true,
      async list() {
        throw new Error("Passkey list unavailable");
      },
      async register() {
        throw new Error("unexpected registration");
      },
      async revoke() {
        throw new Error("unexpected revocation");
      },
    },
  }}
  play={async () => {
    const message = await within(document.body).findByText(
      "Could not load passkeys",
    );
    await expect(message.closest("[data-notification-id]")).not.toBeNull();
  }}
/>

<Story
  name="Registration failure uses a toast"
  args={{
    management: {
      clientSupported: true,
      async list() {
        return [];
      },
      async register() {
        throw new Error("Passkey registration unavailable");
      },
      async revoke() {
        throw new Error("unexpected revocation");
      },
    },
  }}
  play={async ({ canvasElement }) => {
    const canvas = within(canvasElement);
    await userEvent.type(
      await canvas.findByRole("textbox", { name: "Passkey name" }),
      "MacBook Touch ID",
    );
    await userEvent.click(canvas.getByRole("button", { name: "Add passkey" }));
    const message = await within(document.body).findByText(
      "Could not add passkey",
    );
    await expect(message.closest("[data-notification-id]")).not.toBeNull();
  }}
/>

<Story
  name="Revocation failure uses a toast"
  args={{
    management: {
      clientSupported: true,
      async list() {
        return [
          {
            id: "12".repeat(32),
            label: "MacBook Touch ID",
            created_at: 1_796_169_600,
          },
        ];
      },
      async register() {
        throw new Error("unexpected registration");
      },
      async revoke() {
        throw new Error("Passkey revocation unavailable");
      },
    },
  }}
  play={async ({ canvasElement }) => {
    const canvas = within(canvasElement);
    await userEvent.click(
      await canvas.findByRole("button", { name: "Remove MacBook Touch ID" }),
    );
    const message = await within(document.body).findByText(
      "Could not remove passkey",
    );
    await expect(message.closest("[data-notification-id]")).not.toBeNull();
  }}
/>

<Story name="Unsupported connection" args={{ management: undefined }} />
