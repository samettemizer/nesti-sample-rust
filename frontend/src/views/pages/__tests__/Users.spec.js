import { flushPromises, mount } from '@vue/test-utils';
import PrimeVue from 'primevue/config';
import { describe, expect, it, vi } from 'vitest';
import { api } from '@/service/api';
import Users from '@/views/pages/Users.vue';

vi.mock('@/service/api', () => ({
    api: {
        get: vi.fn().mockResolvedValue({
            data: [
                { id: 1, name: 'Admin', email: 'admin@example.com', created_at: '2026-01-01T00:00:00Z', roles: ['admin'] },
                { id: 2, name: 'Ann', email: 'ann@example.com', created_at: '2026-01-02T00:00:00Z', roles: ['viewer'] }
            ],
            links: {},
            meta: { total: 25 }
        })
    }
}));

const TOTAL = '[data-testid="users-total"]';
const ann = { id: 2, name: 'Ann', email: 'ann@example.com', created_at: '2026-01-02T00:00:00Z' };

function pageOf(rows, total) {
    return { data: rows, links: {}, meta: { total } };
}

function mountUsers() {
    return mount(Users, { global: { plugins: [PrimeVue] } });
}

describe('Users', () => {
    it('renders the emails and total of a page', async () => {
        const wrapper = mount(Users, { global: { plugins: [PrimeVue] } });
        await flushPromises();
        expect(wrapper.text()).toContain('admin@example.com');
        expect(wrapper.text()).toContain('ann@example.com');
        expect(wrapper.text()).toContain('viewer');
        expect(wrapper.findComponent({ name: 'DataTable' }).props('totalRecords')).toBe(25);
    });

    it('shows the total of all users, not the rows on the page', async () => {
        api.get.mockResolvedValueOnce(pageOf([ann], 25));
        const wrapper = mountUsers();
        await flushPromises();
        expect(wrapper.find(TOTAL).text()).toBe('25 users');
    });

    it('uses the singular for one user', async () => {
        api.get.mockResolvedValueOnce(pageOf([ann], 1));
        const wrapper = mountUsers();
        await flushPromises();
        expect(wrapper.find(TOTAL).text()).toBe('1 user');
    });

    it('shows zero users for an empty list', async () => {
        api.get.mockResolvedValueOnce(pageOf([], 0));
        const wrapper = mountUsers();
        await flushPromises();
        expect(wrapper.find(TOTAL).text()).toBe('0 users');
        expect(wrapper.text()).toContain('No users found.');
    });

    it('shows no total until the first request has succeeded', async () => {
        let respond;
        api.get.mockReturnValueOnce(
            new Promise((resolve) => {
                respond = resolve;
            })
        );
        const wrapper = mountUsers();
        await flushPromises();
        expect(wrapper.find(TOTAL).exists()).toBe(false);

        respond(pageOf([ann], 25));
        await flushPromises();
        expect(wrapper.find(TOTAL).text()).toBe('25 users');
    });

    it('shows the error and no total when the first request fails', async () => {
        api.get.mockRejectedValueOnce(new Error('Server unavailable'));
        const wrapper = mountUsers();
        await flushPromises();
        expect(wrapper.text()).toContain('Server unavailable');
        expect(wrapper.find(TOTAL).exists()).toBe(false);
    });

    it('keeps the last known total when a page change fails', async () => {
        api.get.mockResolvedValueOnce(pageOf([ann], 25));
        const wrapper = mountUsers();
        await flushPromises();

        api.get.mockRejectedValueOnce(new Error('Server unavailable'));
        wrapper.findComponent({ name: 'DataTable' }).vm.$emit('page', { page: 1 });
        await flushPromises();

        expect(api.get).toHaveBeenLastCalledWith(expect.stringContaining('page=2'));
        expect(wrapper.text()).toContain('Server unavailable');
        expect(wrapper.find(TOTAL).text()).toBe('25 users');
    });
});
