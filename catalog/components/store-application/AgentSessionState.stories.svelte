<script module lang="ts">
  import { storyControl } from "../../fixtures/story-controls.js";
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { expect, userEvent, waitFor, within } from "storybook/test";
  import Fixture from "../../fixtures/AgentExecutionFixture.svelte";
  import { selectAllText } from "../../fixtures/story-keyboard.js";
  const { Story } = defineMeta({
    title: "JJ Store/Agents/Agent session state",
    component: Fixture,
    tags: ["visual-pending", "application"],
    parameters: {
      jjStoreStory: { kind: "application" },
      layout: "fullscreen",
      jjStoreShell: true,
      a11y: { test: "error" },
    },
  });
  function actionStyle(button: HTMLElement, icon: string, circular: boolean) {
    expect(button.querySelector("svg")).toHaveClass(`lucide-${icon}`);
    const box = button.getBoundingClientRect();
    expect(box.width).toBe(box.height);
    const radius = getComputedStyle(button).borderTopLeftRadius;
    const pixels = radius.endsWith("%")
      ? (parseFloat(radius) * box.width) / 100
      : parseFloat(radius);
    expect(pixels >= box.width / 2).toBe(circular);
  }
  async function layout(canvasElement: HTMLElement, label: string) {
    const c = within(canvasElement);
    await storyControl(document.body, "Open fixture conversation");
    const activity = await waitFor(() => {
      const row = canvasElement.querySelector<HTMLElement>(
        '[data-ui-component="community-agent-composer-activity"]',
      );
      expect(row).not.toBeNull();
      expect(row).toHaveTextContent(label);
      return row!;
    });
    await waitFor(() => {
      const transcript = canvasElement.querySelector(".chat-document")!,
        draft = canvasElement.querySelector("[data-chat-next-message]")!;
      expect(
        activity.getBoundingClientRect().top -
          transcript.getBoundingClientRect().bottom,
      ).toBeGreaterThanOrEqual(0);
      expect(
        activity.getBoundingClientRect().top -
          transcript.getBoundingClientRect().bottom,
      ).toBeLessThan(16);
      expect(activity.getBoundingClientRect().bottom).toBeLessThanOrEqual(
        draft.getBoundingClientRect().top,
      );
      const avatar = activity.querySelector(".community-member-avatar")!,
        caption = activity.querySelector(
          ".agent-composer-activity__button > span:last-child",
        )!;
      const a = avatar.getBoundingClientRect(),
        t = caption.getBoundingClientRect();
      const messageAvatar = canvasElement.querySelector(
          ".chat-message-avatar .community-member-avatar",
        )!,
        draftAvatar = draft.querySelector(".community-member-avatar")!;
      expect(
        Math.abs(a.left - messageAvatar.getBoundingClientRect().left),
      ).toBeLessThan(1);
      expect(
        Math.abs(a.left - draftAvatar.getBoundingClientRect().left),
      ).toBeLessThan(1);
      expect(
        Math.abs(a.top + a.height / 2 - t.top - t.height / 2),
      ).toBeLessThan(1);
    });
    return c;
  }
</script>

<Story
  name="Working follows messages and drafted content selects Queue"
  args={{ status: "Working", chatFeedback: "working" }}
  play={async ({ canvasElement }) => {
    const c = await layout(canvasElement, "Working");
    const draft = within(
      c.getByRole("group", { name: "Next message draft" }),
    ).getByRole("textbox");
    const reader = canvasElement.querySelector(
      '.chat-text-block[data-kind="markdown"] .cm-content',
    )!;
    expect(getComputedStyle(draft).fontFamily).toBe(
      getComputedStyle(reader).fontFamily,
    );
    expect(getComputedStyle(draft).fontSize).toBe(
      getComputedStyle(reader).fontSize,
    );
    expect(getComputedStyle(draft).lineHeight).toBe(
      getComputedStyle(reader).lineHeight,
    );
    const stop = c.getByRole("button", { name: "Stop agent" });
    expect(stop).toBeEnabled();
    expect(stop).toHaveAttribute("data-variant", "destructive");
    actionStyle(stop, "square", false);
    await userEvent.click(draft);
    await userEvent.keyboard("Retained follow-up");
    const queue = c.getByRole("button", { name: "Queue message" });
    expect(queue).toBeEnabled();
    expect(queue).toHaveAttribute("data-variant", "default");
    await waitFor(() => actionStyle(queue, "arrow-up", true));
    await userEvent.click(draft);
    await selectAllText();
    await userEvent.keyboard("{Backspace}");
    await userEvent.click(c.getByRole("button", { name: "Stop agent" }));
    const send = await c.findByRole("button", { name: "Send message" });
    await waitFor(() => actionStyle(send, "send-horizontal", true));
    expect(draft).toHaveTextContent("");
    expect(c.queryByRole("button", { name: "Stop agent" })).toBeNull();
    const command = JSON.parse(
      c.getByLabelText("Last session command").textContent!,
    );
    expect(command.action).toEqual({
      action: "cancel",
      target: "55".repeat(16),
    });
    expect(command.session_id).toBe("44".repeat(16));
  }}
/>
<Story
  name="Starting is directly after messages and centred on its avatar"
  args={{ status: "Starting" }}
  play={async ({ canvasElement }) => {
    const c = await layout(canvasElement, "Starting");
    const stop = c.getByRole("button", { name: "Stop agent" });
    expect(stop).toBeEnabled();
    await userEvent.click(stop);
    await waitFor(() => {
      expect(c.queryByRole("button", { name: "Stop agent" })).toBeNull();
      const command = JSON.parse(
        c.getByLabelText("Last session command").textContent!,
      );
      expect(command.action).toEqual({ action: "end" });
    });
  }}
/>
<Story
  name="Interrupted participation outranks a stale Starting receipt"
  args={{ status: "Offline", staleResumeReceipt: true, retainedError: true }}
  play={async ({ canvasElement }) => {
    const c = await layout(canvasElement, "Interrupted");
    expect(
      canvasElement.querySelector(
        '[data-ui-component="community-agent-composer-activity"]',
      ),
    ).toHaveAttribute("data-state", "interrupted");
    expect(c.queryByRole("button", { name: "Stop agent" })).toBeNull();
  }}
/>
