import { expect, test } from '@playwright/test';
import { signIn, stubApi } from './support/session.js';

const isProfileUpdate = (response) => response.request().method() === 'PATCH' && new URL(response.url()).pathname.endsWith('/api/profile');

test('a user changes their name from the menu entry', async ({ page }) => {
    await signIn(page);
    await stubApi(page, {
        'PATCH /api/profile': { id: 1, name: 'Grace', email: 'admin@example.com', created_at: '2026-01-01T00:00:00Z' }
    });
    await page.goto('/');
    await page.evaluate(() => {
        window.e2eNotReloaded = true;
    });

    await page.locator('.layout-menu').getByRole('link', { name: 'Profile' }).click();
    await expect(page).toHaveURL(/\/profile$/);
    const name = page.getByLabel('Name', { exact: true });
    await expect(name).toHaveValue('Admin');
    await expect(page.getByTestId('topbar-user')).toHaveText('Admin');

    await name.fill('Grace');
    const saved = page.waitForResponse(isProfileUpdate);
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    expect((await saved).request().postDataJSON()).toEqual({ name: 'Grace' });

    await expect(page.getByText('Your name has been updated.', { exact: true })).toBeVisible();
    await expect(page.getByTestId('topbar-user')).toHaveText('Grace');
    expect(await page.evaluate(() => window.e2eNotReloaded)).toBe(true);
});

test('the validation error of the API is shown next to the field', async ({ page }) => {
    const message = 'The name field is required.';
    await signIn(page);
    await stubApi(page, {
        'PATCH /api/profile': { status: 422, json: { message, errors: { name: [message] } } }
    });
    await page.goto('/profile');

    await page.getByLabel('Name', { exact: true }).fill('');
    await page.getByRole('button', { name: 'Save', exact: true }).click();

    await expect(page.getByTestId('name-error')).toContainText(message);
    await expect(page.getByText('Your name has been updated.', { exact: true })).toHaveCount(0);
    await expect(page.getByTestId('topbar-user')).toHaveText('Admin');
});
