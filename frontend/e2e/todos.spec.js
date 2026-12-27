import { expect, test } from '@playwright/test';
import { signIn, stubApi } from './support/session.js';

const milk = { id: 1, title: 'Buy milk', done: false, created_at: '2026-01-01T00:00:00Z' };
const plants = { id: 2, title: 'Water plants', done: true, created_at: '2026-01-02T00:00:00Z' };

const items = (page) => page.getByTestId('todo-list').getByRole('listitem');
const checkbox = (page, name) => page.getByRole('checkbox', { name, exact: true });

test.beforeEach(async ({ page }) => {
    await signIn(page);
    await stubApi(page, { 'GET /api/todos': { data: [milk, plants] } });
});

test('the menu opens the to-do list', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('link', { name: 'To-dos' }).click();
    await expect(page).toHaveURL(/\/todos$/);
    await expect(items(page)).toHaveText(['Buy milk', 'Water plants']);
    await expect(checkbox(page, 'Buy milk')).not.toBeChecked();
    await expect(checkbox(page, 'Water plants')).toBeChecked();
});

test('a new to-do appears at the end of the list', async ({ page }) => {
    await stubApi(page, {
        'POST /api/todos': { status: 201, json: { data: { id: 3, title: 'Call Ann', done: false, created_at: '2026-01-03T00:00:00Z' } } }
    });
    await page.goto('/todos');
    await expect(items(page)).toHaveText(['Buy milk', 'Water plants']);

    const field = page.getByLabel('New to-do', { exact: true });
    await field.fill('Call Ann');
    const saved = page.waitForResponse((response) => response.request().method() === 'POST' && response.url().endsWith('/api/todos'));
    await page.getByRole('button', { name: 'Add', exact: true }).click();
    expect((await saved).request().postDataJSON()).toEqual({ title: 'Call Ann' });

    await expect(items(page)).toHaveText(['Buy milk', 'Water plants', 'Call Ann']);
    await expect(field).toHaveValue('');
});

test('ticking a to-do saves the change', async ({ page }) => {
    await stubApi(page, { 'PATCH /api/todos/1': { data: { ...milk, done: true } } });
    await page.goto('/todos');

    const saved = page.waitForResponse((response) => response.request().method() === 'PATCH' && response.url().endsWith('/api/todos/1'));
    await checkbox(page, 'Buy milk').click();
    expect((await saved).request().postDataJSON()).toEqual({ done: true });

    await expect(checkbox(page, 'Buy milk')).toBeEnabled();
    await expect(checkbox(page, 'Buy milk')).toBeChecked();
});

test('the validation error of the API is shown by the field', async ({ page }) => {
    const message = 'The title field is required.';
    await stubApi(page, {
        'POST /api/todos': { status: 422, json: { message, errors: { title: [message] } } }
    });
    await page.goto('/todos');
    await expect(items(page)).toHaveText(['Buy milk', 'Water plants']);

    await page.getByRole('button', { name: 'Add', exact: true }).click();
    await expect(page.locator('form').getByText(message, { exact: true })).toBeVisible();
    await expect(items(page)).toHaveText(['Buy milk', 'Water plants']);
});
