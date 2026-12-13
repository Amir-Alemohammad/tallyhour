import { render } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { user } from "../../test/user";
import AppShellHarness from "./AppShellHarness.svelte";

describe("AppShell", () => {
  it("shows the tracker snippet first", () => {
    const { getByText } = render(AppShellHarness);
    expect(getByText("Tracker body")).toBeInTheDocument();
  });

  it("shows the placeholder for screens not built yet", async () => {
    const { getByRole, getByText, queryByText } = render(AppShellHarness);
    await user.click(getByRole("button", { name: "Calendar" }));
    expect(getByRole("heading", { name: "Calendar" })).toBeInTheDocument();
    expect(getByText("Coming in a later version.")).toBeInTheDocument();
    expect(queryByText("Tracker body")).toBeNull();
  });

  it("renders the reports snippet on Reports", async () => {
    const { getByRole, getByText, queryByText } = render(AppShellHarness);
    await user.click(getByRole("button", { name: "Reports" }));
    expect(getByText("Reports body")).toBeInTheDocument();
    expect(queryByText("Coming in a later version.")).toBeNull();
  });

  it("routes Projects and Settings to their snippets", async () => {
    const { getByRole, getByText } = render(AppShellHarness);
    await user.click(getByRole("button", { name: "Projects" }));
    expect(getByText("Projects body")).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Settings" }));
    expect(getByText("Settings body")).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Calendar" }));
    expect(getByText("Coming in a later version.")).toBeInTheDocument();
  });
});
