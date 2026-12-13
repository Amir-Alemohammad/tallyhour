import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { MOCK_PROJECT_PALETTE } from "../../../constants/mock";
import { ProjectDraft } from "../../../services/ProjectDraft";
import { FakeProjectsApi } from "../../../stores/__tests__/support/FakeProjectsApi";
import { user } from "../../../test/user";
import ProjectDialog from "../ProjectDialog.svelte";

function renderDialog(onsave: () => Promise<string | null>, onclose = vi.fn()) {
  const draft = ProjectDraft.fromRow(FakeProjectsApi.row());
  return {
    onclose,
    ...render(ProjectDialog, { draft, palette: [...MOCK_PROJECT_PALETTE], onsave, onclose }),
  };
}

describe("ProjectDialog", () => {
  it("shows the server message inline and stays open", async () => {
    const onsave = vi.fn().mockResolvedValue("The name “Ops” is already taken");
    const { getByRole, onclose } = renderDialog(onsave);
    await user.click(getByRole("button", { name: "Save project" }));
    expect(getByRole("alert")).toHaveTextContent("The name “Ops” is already taken");
    expect(getByRole("dialog", { name: "Edit project" })).toBeInTheDocument();
    expect(onclose).not.toHaveBeenCalled();
  });

  it("closes when the save succeeds", async () => {
    const onsave = vi.fn().mockResolvedValue(null);
    const { getByRole, onclose } = renderDialog(onsave);
    await user.click(getByRole("button", { name: "Save project" }));
    expect(onclose).toHaveBeenCalledTimes(1);
  });

  it("saves the edited fields", async () => {
    const onsave = vi.fn().mockResolvedValue(null);
    const { getByRole, getByLabelText } = renderDialog(onsave);
    await user.clear(getByLabelText("Estimate (hours, 0 = none)"));
    await user.type(getByLabelText("Estimate (hours, 0 = none)"), "12");
    await user.click(getByRole("button", { name: "Color #2BB3A3" }));
    await user.click(getByRole("checkbox", { name: "Billable by default" }));
    await user.click(getByRole("button", { name: "Save project" }));
    expect(onsave).toHaveBeenCalledWith(
      expect.objectContaining({ id: 1, color: "#2BB3A3", estimate: "12", billable_default: false }),
    );
  });

  it("Cancel closes without saving", async () => {
    const onsave = vi.fn();
    const { getByRole, onclose } = renderDialog(onsave);
    await user.click(getByRole("button", { name: "Cancel" }));
    expect(onclose).toHaveBeenCalledTimes(1);
    expect(onsave).not.toHaveBeenCalled();
  });
});
