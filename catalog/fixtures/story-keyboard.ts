import { userEvent } from "storybook/test";

export async function selectAllText() {
  await userEvent.keyboard(
    navigator.platform.includes("Mac")
      ? "{Meta>}a{/Meta}"
      : "{Control>}a{/Control}",
  );
}
