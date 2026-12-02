<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { expect, userEvent, waitFor, within } from "storybook/test";
  import HistoryImportFixture from "../../fixtures/HistoryImportFixture.svelte";
  const { Story } = defineMeta({
    title: "JJ Store/Settings/Local History Import",
    component: HistoryImportFixture,
    tags: ["visual-pending", "component"],
    parameters: {
      jjStoreStory: {
        kind: "component",
        subject: "web/src/lib/ui/store-settings/StoreHistoryImport.svelte",
      },
    },
  });
  async function choose(canvasElement: HTMLElement) {
    const canvas = within(canvasElement);
    await userEvent.click(
      await canvas.findByRole("button", {
        name: "Enable local history import",
      }),
    );
    await userEvent.click(
      await canvas.findByRole("button", { name: "Cursor" }),
    );
    const source = await canvas.findByRole("button", {
      name: "cursor test session",
    });
    source.focus();
    await userEvent.keyboard("{Enter}");
    return canvas;
  }
  async function preview(canvasElement: HTMLElement) {
    const canvas = await choose(canvasElement);
    await expect(
      await canvas.findByText("The local transcript is ready."),
    ).toBeVisible();
    return canvas;
  }
</script>

<Story
  name="Select, preview and import a session"
  play={async ({ canvasElement }) => {
    const canvas = await preview(canvasElement);
    await userEvent.click(
      await canvas.findByRole("button", { name: "Import snapshot" }),
    );
    await expect(
      await canvas.findByRole("link", { name: "Open session" }),
    ).toBeVisible();
  }}
/>

<Story
  name="An unconfirmed import can retry its original request"
  args={{ loseResponse: true }}
  play={async ({ canvasElement }) => {
    const canvas = await preview(canvasElement);
    await userEvent.click(
      await canvas.findByRole("button", { name: "Import snapshot" }),
    );
    const notifications = within(canvasElement.ownerDocument.body);
    await expect(
      await notifications.findByText(
        "The import outcome is unconfirmed. Inspect or retry the original request.",
      ),
    ).toBeVisible();
    await userEvent.click(
      await canvas.findByRole("button", { name: "Retry original request" }),
    );
    await expect(
      await canvas.findByRole("link", { name: "Open session" }),
    ).toBeVisible();
  }}
/>

<Story
  name="A changed preview can reload in a narrow layout"
  args={{ staleOnce: true, narrow: true }}
  play={async ({ canvasElement }) => {
    const canvas = await choose(canvasElement);
    const notifications = within(canvasElement.ownerDocument.body);
    await expect(
      await notifications.findByText(
        "This session changed or could not be verified. Reload the preview to try again.",
      ),
    ).toBeVisible();
    await expect(
      canvas.getByRole("button", { name: "Import snapshot" }),
    ).toBeDisabled();
    await userEvent.click(
      canvas.getByRole("button", { name: "Reload preview" }),
    );
    await expect(
      await canvas.findByText("The local transcript is ready."),
    ).toBeVisible();
    await userEvent.click(canvas.getByRole("button", { name: /^Sessions$/ }));
    await waitFor(() =>
      expect(
        canvas.getByRole("button", { name: "cursor test session" }),
      ).toHaveFocus(),
    );
  }}
/>
