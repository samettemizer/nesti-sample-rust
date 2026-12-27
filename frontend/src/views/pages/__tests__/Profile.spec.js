import { useAuth } from '@/composables/useAuth';
import Profile from '@/views/pages/Profile.vue';
import { flushPromises, mount } from '@vue/test-utils';
import PrimeVue from 'primevue/config';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('@/router', () => ({ default: { push: vi.fn() } }));

const SUCCESS = 'Your name has been updated.';
const current = { id: 1, name: 'Ada', email: 'ada@example.com', created_at: '2026-01-01T00:00:00Z' };
const updated = { ...current, name: 'Grace' };

function response(status, body) {
    return {
        status,
        ok: status >= 200 && status < 300,
        statusText: 'status',
        json: () => Promise.resolve(body)
    };
}

describe('Profile', () => {
    const { user } = useAuth();
    let fetchMock;
    let wrapper;

    beforeEach(() => {
        localStorage.setItem('auth_token', 'secret');
        localStorage.setItem('auth_user', JSON.stringify(current));
        user.value = { ...current };
        fetchMock = vi.fn();
        vi.stubGlobal('fetch', fetchMock);
        wrapper = mount(Profile, { global: { plugins: [PrimeVue] } });
    });

    afterEach(() => {
        wrapper.unmount();
        user.value = null;
        localStorage.clear();
        vi.unstubAllGlobals();
    });

    async function save(name) {
        await wrapper.get('#name').setValue(name);
        await wrapper.get('form').trigger('submit');
    }

    it('fills in the current name', () => {
        expect(wrapper.get('#name').element.value).toBe('Ada');
    });

    it('saves the entered name and updates the signed-in user', async () => {
        fetchMock.mockResolvedValue(response(200, updated));
        await save('Grace');
        await flushPromises();

        const [url, options] = fetchMock.mock.calls[0];
        expect(url).toMatch(/\/api\/profile$/);
        expect(options.method).toBe('PATCH');
        expect(JSON.parse(options.body)).toEqual({ name: 'Grace' });
        expect(wrapper.text()).toContain(SUCCESS);
        expect(user.value).toEqual(updated);
        expect(JSON.parse(localStorage.getItem('auth_user'))).toEqual(updated);
    });

    it('shows the validation error of the API next to the field', async () => {
        const message = 'The name field is required.';
        fetchMock.mockResolvedValue(response(422, { message: 'Invalid.', errors: { name: [message] } }));
        await save('');
        await flushPromises();

        expect(wrapper.get('[data-testid="name-error"]').text()).toContain(message);
        expect(wrapper.text()).not.toContain(SUCCESS);
        expect(wrapper.get('#name').element.value).toBe('');
        expect(user.value).toEqual(current);
        expect(JSON.parse(localStorage.getItem('auth_user'))).toEqual(current);
    });

    it('shows a general error when saving fails otherwise', async () => {
        fetchMock.mockResolvedValue(response(500, { message: 'Server Error' }));
        await save('Grace');
        await flushPromises();

        expect(wrapper.text()).toContain('Server Error');
        expect(wrapper.find('[data-testid="name-error"]').exists()).toBe(false);
        expect(wrapper.text()).not.toContain(SUCCESS);
        expect(user.value).toEqual(current);
    });

    it('disables Save while the request is pending', async () => {
        let answer;
        fetchMock.mockReturnValue(
            new Promise((resolve) => {
                answer = resolve;
            })
        );
        const button = wrapper.get('button[type="submit"]');
        expect(button.element.disabled).toBe(false);

        await save('Grace');
        expect(button.element.disabled).toBe(true);

        answer(response(200, updated));
        await flushPromises();
        expect(button.element.disabled).toBe(false);
    });
});
