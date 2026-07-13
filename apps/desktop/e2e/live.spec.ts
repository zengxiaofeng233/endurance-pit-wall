import { expect, test } from '@playwright/test'

test('Mock completes a lap and preserves it after source switch', async ({ page }) => {
  await page.goto('/')
  await expect(page.getByText('排班控制台')).toBeVisible()
  await expect(page.getByTestId('connection-status')).toContainText('等待游戏')
  const before = Number(await page.locator('.live-value').textContent())
  await page.getByTestId('complete-lap').click()
  await expect(page.locator('.live-value')).toHaveText(String(before + 1))
  await page.getByRole('button', { name: '切换遥测源' }).click()
  await expect(page.locator('.live-value')).toHaveText(String(before + 1))
  await page.getByRole('button', { name: 'LAPS' }).click()
  await expect(page.getByText('逐圈记录')).toBeVisible()
})
