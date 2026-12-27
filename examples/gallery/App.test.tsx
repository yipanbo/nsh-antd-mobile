import { expect, open, test } from "nsh/test";

test("renders the nsh-antd-mobile gallery", async () => {
  const app = await open("./App.tsx");
  expect(app.texts()).toContain("nsh-antd-mobile");
  expect(app.texts()).toContain("主要");
  expect(app.texts()).toContain("第一项");
  expect(app.texts()).toContain("暂无数据");
});
