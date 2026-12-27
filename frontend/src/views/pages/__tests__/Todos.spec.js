import { api, ApiError } from '@/service/api';
import Todos from '@/views/pages/Todos.vue';
import { flushPromises, mount } from '@vue/test-utils';
import PrimeVue from 'primevue/config';
import { afterEach, describe, expect, it, vi } from 'vitest';

const milk = { id: 4, title: 'Buy milk', done: false, created_at: '2026-01-01T00:00:00Z' };
const plants = { id: 9, title: 'Water plants', done: true, created_at: '2026-01-02T00:00:00Z' };

let wrapper;

async function mountPage(rows = [milk, plants]) {
    vi.spyOn(api, 'get').mockResolvedValue({ data: rows.map((row) => ({ ...row })) });
    wrapper = mount(Todos, { global: { plugins: [PrimeVue] } });
    await flushPromises();
}

const titles = () => wrapper.findAll('li').map((item) => item.text());
const checkboxes = () => wrapper.findAll('input[type="checkbox"]');
const field = () => wrapper.find('#todo-title');

async function submit(text) {
    await field().setValue(text);
    await wrapper.find('form').trigger('submit');
    await flushPromises();
}

describe('Todos', () => {
    afterEach(() => {
        wrapper?.unmount();
        vi.restoreAllMocks();
    });

    it('shows the to-dos in API order with their state', async () => {
        await mountPage();
        expect(api.get).toHaveBeenCalledWith('/todos');
        expect(titles()).toEqual(['Buy milk', 'Water plants']);
        expect(checkboxes().map((box) => box.element.checked)).toEqual([false, true]);
    });

    it('shows the empty state', async () => {
        await mountPage([]);
        expect(wrapper.text()).toContain('No to-dos yet.');
    });

    it('shows an error when loading fails', async () => {
        vi.spyOn(api, 'get').mockRejectedValue(new ApiError(500, 'Server Error'));
        wrapper = mount(Todos, { global: { plugins: [PrimeVue] } });
        await flushPromises();
        expect(wrapper.text()).toContain('Server Error');
        expect(wrapper.text()).not.toContain('No to-dos yet.');
    });

    it('appends a new to-do and clears the field', async () => {
        await mountPage();
        const post = vi.spyOn(api, 'post').mockResolvedValue({ data: { id: 12, title: 'Call Ann', done: false, created_at: '2026-01-03T00:00:00Z' } });
        await submit('Call Ann');
        expect(post).toHaveBeenCalledWith('/todos', { title: 'Call Ann' });
        expect(titles()).toEqual(['Buy milk', 'Water plants', 'Call Ann']);
        expect(field().element.value).toBe('');
    });

    it('shows the validation error by the field, keeps the text and clears the error on the next submit', async () => {
        await mountPage();
        const message = 'The title is too long.';
        const post = vi.spyOn(api, 'post').mockRejectedValueOnce(new ApiError(422, 'Invalid.', { title: [message] }));
        await submit('Too long');
        expect(wrapper.find('form').text()).toContain(message);
        expect(field().element.value).toBe('Too long');
        expect(titles()).toEqual(['Buy milk', 'Water plants']);

        post.mockResolvedValueOnce({ data: { id: 12, title: 'Short', done: false, created_at: '2026-01-03T00:00:00Z' } });
        await submit('Short');
        expect(wrapper.text()).not.toContain(message);
    });

    it('saves a ticked checkbox', async () => {
        await mountPage();
        const patch = vi.spyOn(api, 'patch').mockResolvedValue({ data: { ...milk, done: true } });
        await checkboxes()[0].setValue(true);
        await flushPromises();
        expect(patch).toHaveBeenCalledWith('/todos/4', { done: true });
        expect(checkboxes()[0].element.checked).toBe(true);
    });

    it('restores the checkbox and shows an error when saving fails', async () => {
        await mountPage();
        vi.spyOn(api, 'patch').mockRejectedValue(new ApiError(500, 'Could not save'));
        await checkboxes()[0].setValue(true);
        await flushPromises();
        expect(checkboxes()[0].element.checked).toBe(false);
        expect(wrapper.text()).toContain('Could not save');
    });
});
