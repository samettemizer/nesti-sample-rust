import { expect, test } from '@playwright/test';
import { signIn, stubApi } from './support/session.js';

test('the users table shows the API rows', async ({ page }) => {
    await signIn(page);
    await page.route('**/api/users*', (route) =>
        route.fulfill({
            json: {
                data: [
                    { id: 1, name: 'Admin', email: 'admin@example.com', created_at: '2026-01-01T00:00:00Z' },
                    { id: 2, name: 'Ann', email: 'ann@example.com', created_at: '2026-01-02T00:00:00Z' }
                ],
                links: {},
                meta: { total: 2 }
            }
        })
    );
    await page.goto('/users');
    await expect(page.getByText('admin@example.com')).toBeVisible();
    await expect(page.getByText('ann@example.com')).toBeVisible();
});

test('the total number of users is shown above the table', async ({ page }) => {
    await signIn(page);
    await stubApi(page, {
        'GET /api/users': {
            data: [
                { id: 1, name: 'Admin', email: 'admin@example.com', created_at: '2026-01-01T00:00:00Z' },
                { id: 2, name: 'Ann', email: 'ann@example.com', created_at: '2026-01-02T00:00:00Z' }
            ],
            links: {},
            meta: { total: 25 }
        }
    });
    await page.goto('/users');

    const total = page.getByTestId('users-total');
    const table = page.getByRole('table');
    await expect(total).toHaveText('25 users');
    await expect(total).toBeVisible();
    await expect(table).toBeVisible();

    const totalBox = await total.boundingBox();
    const tableBox = await table.boundingBox();
    expect(totalBox.y + totalBox.height).toBeLessThanOrEqual(tableBox.y);
});

test('a single user is counted in the singular', async ({ page }) => {
    await signIn(page);
    await stubApi(page, {
        'GET /api/users': {
            data: [{ id: 1, name: 'Admin', email: 'admin@example.com', created_at: '2026-01-01T00:00:00Z' }],
            links: {},
            meta: { total: 1 }
        }
    });
    await page.goto('/users');
    await expect(page.getByTestId('users-total')).toHaveText('1 user');
});
