import { expect, test } from '@playwright/test';
import { signIn, stubApi } from './support/session.js';

const list = {
    data: [{ id: 1, title: 'Office closed', message: 'We are back on Monday.', created_at: '2026-01-01T00:00:00Z' }]
};

test('the menu entry opens the announcements', async ({ page }) => {
    await signIn(page);
    await stubApi(page, { 'GET /api/announcements': list });
    await page.goto('/');
    await page.locator('.layout-menu').getByText('Announcements', { exact: true }).click();
    await expect(page).toHaveURL(/\/announcements$/);
    await expect(page.getByText('Office closed', { exact: true })).toBeVisible();
    await expect(page.getByText('We are back on Monday.', { exact: true })).toBeVisible();
});

test('a published announcement appears at the top of the list', async ({ page }) => {
    await signIn(page);
    await stubApi(page, {
        'GET /api/announcements': list,
        'POST /api/announcements': {
            status: 201,
            json: { data: { id: 2, title: 'New printer', message: 'It is on the second floor.', created_at: '2026-01-02T00:00:00Z' } }
        }
    });
    await page.goto('/announcements');
    await expect(page.getByText('Office closed', { exact: true })).toBeVisible();

    await page.getByLabel('Title', { exact: true }).fill('New printer');
    await page.getByLabel('Message', { exact: true }).fill('It is on the second floor.');
    const response = page.waitForResponse((res) => res.request().method() === 'POST' && res.url().endsWith('/api/announcements'));
    await page.getByRole('button', { name: 'Publish' }).click();
    expect((await response).request().postDataJSON()).toEqual({ title: 'New printer', message: 'It is on the second floor.' });

    const announcements = page.getByTestId('announcement');
    await expect(announcements.first()).toContainText('New printer');
    await expect(announcements.first()).toContainText('It is on the second floor.');
    await expect(announcements.nth(1)).toContainText('Office closed');
    await expect(page.getByLabel('Title', { exact: true })).toHaveValue('');
});

test('validation errors appear next to their fields', async ({ page }) => {
    await signIn(page);
    await stubApi(page, {
        'GET /api/announcements': list,
        'POST /api/announcements': {
            status: 422,
            json: { message: 'Invalid.', errors: { title: ['The title is not valid.'], message: ['The message is not valid.'] } }
        }
    });
    await page.goto('/announcements');
    await page.getByRole('button', { name: 'Publish' }).click();
    await expect(page.getByTestId('title-field').getByText('The title is not valid.', { exact: true })).toBeVisible();
    await expect(page.getByTestId('message-field').getByText('The message is not valid.', { exact: true })).toBeVisible();
});
