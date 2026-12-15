import { expect, open, test } from "nsh/test";

test("renders the nsh-antd component gallery", async () => {
  const app = await open("./App.tsx");
  expect(app.texts()).toContain("nsh-antd · Ant Design for Native Shell");
  expect(app.texts()).toContain("Primary");
  expect(app.texts()).toContain("Please input");
});
