import { flushPromises, mount } from '@vue/test-utils';
import PrimeVue from 'primevue/config';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Announcements from '@/views/pages/Announcements.vue';

const existing = [
    { id: 2, title: 'Second notice', message: 'Newer message', created_at: '2026-01-02T00:00:00Z' },
    { id: 1, title: 'First notice', message: 'Older message', created_at: '2026-01-01T00:00:00Z' }
];
const published = { id: 3, title: 'Fresh notice', message: 'Just published', created_at: '2026-01-03T00:00:00Z' };
const invalid = {
    status: 422,
    body: { message: 'Invalid.', errors: { title: ['The title is not valid.'], message: ['The message is not valid.'] } }
};

function stubFetch({ list = { status: 200, body: { data: existing } }, publish = { status: 201, body: { data: published } } } = {}) {
    const answers = { list, publish };
    const fetchMock = vi.fn(async (url, options) => {
        const { status, body } = options.method === 'POST' ? answers.publish : answers.list;
        return { status, ok: status >= 200 && status < 300, statusText: 'status', json: async () => body };
    });
    vi.stubGlobal('fetch', fetchMock);
    return { fetchMock, answers };
}

async function mountPage() {
    const wrapper = mount(Announcements, { global: { plugins: [PrimeVue] } });
    await flushPromises();
    return wrapper;
}

async function publish(wrapper, title, message) {
    await wrapper.find('#announcement-title').setValue(title);
    await wrapper.find('#announcement-message').setValue(message);
    await wrapper.find('form').trigger('submit');
    await flushPromises();
}

const items = (wrapper) => wrapper.findAll('[data-testid="announcement"]').map((item) => item.text());

describe('Announcements', () => {
    afterEach(() => vi.unstubAllGlobals());

    it('renders the announcements in API order', async () => {
        stubFetch();
        const rows = items(await mountPage());
        expect(rows[0]).toContain('Second notice');
        expect(rows[0]).toContain('Newer message');
        expect(rows[1]).toContain('First notice');
        expect(rows[1]).toContain('Older message');
    });

    it('shows an empty state', async () => {
        stubFetch({ list: { status: 200, body: { data: [] } } });
        const wrapper = await mountPage();
        expect(wrapper.text()).toContain('No announcements yet.');
    });

    it('publishes an announcement, puts it first and clears the form', async () => {
        const { fetchMock } = stubFetch();
        const wrapper = await mountPage();
        await publish(wrapper, 'Fresh notice', 'Just published');

        const [url, options] = fetchMock.mock.calls.find(([, request]) => request.method === 'POST');
        expect(url).toMatch(/\/api\/announcements$/);
        expect(JSON.parse(options.body)).toEqual({ title: 'Fresh notice', message: 'Just published' });

        const rows = items(wrapper);
        expect(rows[0]).toContain('Fresh notice');
        expect(rows[0]).toContain('Just published');
        expect(rows[1]).toContain('Second notice');
        expect(wrapper.find('#announcement-title').element.value).toBe('');
        expect(wrapper.find('#announcement-message').element.value).toBe('');
    });

    it('shows validation errors beside the fields until publishing succeeds', async () => {
        const { answers } = stubFetch({ publish: invalid });
        const wrapper = await mountPage();
        await publish(wrapper, 'Rejected title', 'Rejected message');

        expect(wrapper.find('[data-testid="title-field"]').text()).toContain('The title is not valid.');
        expect(wrapper.find('[data-testid="message-field"]').text()).toContain('The message is not valid.');
        expect(wrapper.find('#announcement-title').element.value).toBe('Rejected title');
        expect(wrapper.find('#announcement-message').element.value).toBe('Rejected message');

        answers.publish = { status: 201, body: { data: published } };
        await publish(wrapper, 'Fresh notice', 'Just published');
        expect(wrapper.text()).not.toContain('The title is not valid.');
        expect(wrapper.text()).not.toContain('The message is not valid.');
        expect(items(wrapper)[0]).toContain('Fresh notice');
    });

    it('shows a general error when loading fails', async () => {
        stubFetch({ list: { status: 500, body: { message: 'Server Error' } } });
        const wrapper = await mountPage();
        expect(wrapper.text()).toContain('Server Error');
        expect(wrapper.text()).not.toContain('No announcements yet.');
    });

    it('shows a general error and keeps the input when publishing fails', async () => {
        stubFetch({ publish: { status: 500, body: { message: 'Server Error' } } });
        const wrapper = await mountPage();
        await publish(wrapper, 'Kept title', 'Kept message');
        expect(wrapper.text()).toContain('Server Error');
        expect(wrapper.find('#announcement-title').element.value).toBe('Kept title');
        expect(wrapper.find('#announcement-message').element.value).toBe('Kept message');
    });
});
