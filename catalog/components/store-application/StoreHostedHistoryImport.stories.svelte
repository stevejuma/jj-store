<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { expect, userEvent, waitFor, within } from "storybook/test";
  import HostedHistoryImportFixture from "../../fixtures/HostedHistoryImportFixture.svelte";
  const { Story } = defineMeta({
    title: "JJ Store/Agents/Hosted history import",
    component: HostedHistoryImportFixture,
    tags: ["visual-pending", "component"],
    parameters: {
      jjStoreStory: {
        kind: "component",
        subject:
          "web/src/lib/ui/store-collaboration/StoreHostedHistoryImport.svelte",
      },
    },
  });

  async function choose(canvasElement: HTMLElement, directory: boolean) {
    const body = within(canvasElement.ownerDocument.body);
    const dialog = await body.findByRole("dialog", {
      name: "Import local sessions",
    });
    const view = within(dialog);
    const fixture = within(canvasElement);
    await userEvent.selectOptions(
      view.getByLabelText("Source format"),
      "cursor",
    );
    const input = dialog.querySelector<HTMLInputElement>(
      directory
        ? "input[webkitdirectory]"
        : "input[type=file]:not([webkitdirectory])",
    );
    if (!input) throw new Error("File input unavailable");
    const chosen = new File(["chosen transcript"], "chosen.jsonl");
    const files = directory
      ? [new File(["unselected"], "other.jsonl"), chosen]
      : chosen;
    await userEvent.upload(input, files);
    if (directory)
      await userEvent.selectOptions(
        view.getByLabelText("Transcript file"),
        "1",
      );
    await expect(fixture.getByTestId("uploaded-file").textContent).toBe("");
    await userEvent.click(
      view.getByRole("button", { name: "Upload and preview" }),
    );
    await expect(await view.findByText("Sanitized transcript")).toBeVisible();
    await expect(fixture.getByTestId("uploaded-file")).toHaveTextContent(
      "chosen.jsonl",
    );
    return { body, view, fixture };
  }
</script>

<Story
  name="Only the selected folder file is uploaded"
  play={async ({ canvasElement }) => {
    const { view, fixture } = await choose(canvasElement, true);
    await userEvent.click(
      view.getByRole("button", { name: "Import snapshot" }),
    );
    await userEvent.click(
      await view.findByRole("button", { name: "Open session" }),
    );
    await expect(
      fixture.getByText("Opened the imported session."),
    ).toBeVisible();
  }}
/>

<Story
  name="Retry keeps the exact hosted request"
  args={{ loseResponse: true }}
  play={async ({ canvasElement }) => {
    const { body, view } = await choose(canvasElement, false);
    await userEvent.click(
      view.getByRole("button", { name: "Import snapshot" }),
    );
    await expect(
      await body.findByText(
        "The outcome is unconfirmed. Check or retry the original request.",
      ),
    ).toBeVisible();
    await userEvent.click(
      view.getByRole("button", { name: "Retry original request" }),
    );
    await expect(
      await view.findByRole("button", { name: "Open session" }),
    ).toBeVisible();
  }}
/>

<Story
  name="File and preview refusals allow a new selection"
  args={{ expirePreview: true }}
  play={async ({ canvasElement }) => {
    const body = within(canvasElement.ownerDocument.body);
    const dialog = await body.findByRole("dialog");
    const view = within(dialog);
    const directoryInput = dialog.querySelector<HTMLInputElement>(
      "input[webkitdirectory]",
    );
    const fileInput = dialog.querySelector<HTMLInputElement>(
      "input[type=file]:not([webkitdirectory])",
    );
    if (!directoryInput || !fileInput)
      throw new Error("File inputs unavailable");

    await userEvent.upload(directoryInput, new File(["text"], "notes.txt"));
    await waitFor(() =>
      expect(
        body.getByText(
          "Choose a folder or file containing a supported JSONL transcript.",
        ),
      ).toBeVisible(),
    );

    await userEvent.upload(
      fileInput,
      new File(["a".repeat(1025)], "large.jsonl"),
    );
    await userEvent.click(
      view.getByRole("button", { name: "Upload and preview" }),
    );
    await waitFor(() =>
      expect(
        body.getByText(
          "Choose a nonempty file within this server’s upload limit.",
        ),
      ).toBeVisible(),
    );

    await userEvent.upload(fileInput, new File(["malformed"], "bad.jsonl"));
    await userEvent.click(
      view.getByRole("button", { name: "Upload and preview" }),
    );
    await waitFor(() =>
      expect(
        body.getByText(
          "This file could not be uploaded or previewed. Check the selected format and try again.",
        ),
      ).toBeVisible(),
    );

    await choose(canvasElement, false);
    await userEvent.click(
      view.getByRole("button", { name: "Import snapshot" }),
    );
    await waitFor(() =>
      expect(
        body.getByText(
          "The snapshot was not accepted. Upload the file again to refresh its preview.",
        ),
      ).toBeVisible(),
    );
    await expect(
      view.getByRole("button", { name: "Upload and preview" }),
    ).toBeEnabled();
  }}
/>
