// @vitest-environment jsdom
import { afterEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { Atmosphere, SpotlightCard } from "./Atmosphere";
import { defaults, useApp } from "../store";
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  useApp.setState({ settings: defaults });
});
it("pauses decoration when the document is hidden", () => {
  vi.spyOn(document, "hidden", "get").mockReturnValue(true);
  const { unmount } = render(<Atmosphere />);
  fireEvent(document, new Event("visibilitychange"));
  expect(document.documentElement.dataset.hidden).toBe("true");
  unmount();
  document.documentElement.dataset.hidden = "false";
  fireEvent(document, new Event("visibilitychange"));
  expect(document.documentElement.dataset.hidden).toBe("false");
});
it("does not track pointer lighting when reduced motion is selected", () => {
  useApp.setState({ settings: { ...defaults, reduced_motion: true } });
  const { container } = render(<SpotlightCard>content</SpotlightCard>);
  const card = container.querySelector("section")!;
  fireEvent.pointerMove(card, { clientX: 80, clientY: 40 });
  expect(card.style.getPropertyValue("--spot-x")).toBe("");
});
