<script setup>
import { api } from '@/service/api';
import { onMounted, ref } from 'vue';

const announcements = ref([]);
const loading = ref(false);
const loadError = ref('');

const title = ref('');
const message = ref('');
const publishing = ref(false);
const publishError = ref('');
const errors = ref({});

async function load() {
    loading.value = true;
    loadError.value = '';
    try {
        const result = await api.get('/announcements');
        announcements.value = result.data;
    } catch (exc) {
        loadError.value = exc.message || 'The announcements could not be loaded.';
    } finally {
        loading.value = false;
    }
}

async function publish() {
    if (publishing.value) return;
    publishing.value = true;
    publishError.value = '';
    errors.value = {};
    try {
        const result = await api.post('/announcements', { title: title.value, message: message.value });
        announcements.value = [result.data, ...announcements.value];
        title.value = '';
        message.value = '';
    } catch (exc) {
        if (exc.status === 422 && (exc.errors?.title || exc.errors?.message)) {
            errors.value = exc.errors;
        } else {
            publishError.value = exc.message || 'The announcement could not be published.';
        }
    } finally {
        publishing.value = false;
    }
}

onMounted(load);
</script>

<template>
    <div class="flex flex-col gap-6">
        <Card>
            <template #title>Announcements</template>
            <template #content>
                <form class="flex flex-col gap-4" novalidate @submit.prevent="publish">
                    <Message v-if="publishError" severity="error">{{ publishError }}</Message>

                    <div class="flex flex-col gap-2" data-testid="title-field">
                        <label for="announcement-title">Title</label>
                        <InputText
                            id="announcement-title"
                            v-model="title"
                            type="text"
                            fluid
                            :invalid="!!errors.title"
                            :aria-describedby="errors.title ? 'announcement-title-error' : undefined"
                        />
                        <Message v-if="errors.title" id="announcement-title-error" severity="error" size="small" variant="simple">{{ errors.title[0] }}</Message>
                    </div>

                    <div class="flex flex-col gap-2" data-testid="message-field">
                        <label for="announcement-message">Message</label>
                        <Textarea
                            id="announcement-message"
                            v-model="message"
                            rows="4"
                            fluid
                            :invalid="!!errors.message"
                            :aria-describedby="errors.message ? 'announcement-message-error' : undefined"
                        />
                        <Message v-if="errors.message" id="announcement-message-error" severity="error" size="small" variant="simple">{{ errors.message[0] }}</Message>
                    </div>

                    <div>
                        <Button type="submit" label="Publish" :loading="publishing" :disabled="loading || publishing" />
                    </div>
                </form>
            </template>
        </Card>

        <Message v-if="loadError" severity="error">{{ loadError }}</Message>

        <ul v-if="announcements.length" class="list-none p-0 m-0 flex flex-col gap-4">
            <li v-for="announcement in announcements" :key="announcement.id" data-testid="announcement">
                <Card>
                    <template #title>
                        <span class="break-words">{{ announcement.title }}</span>
                    </template>
                    <template #content>
                        <p class="m-0 whitespace-pre-line break-words">{{ announcement.message }}</p>
                    </template>
                </Card>
            </li>
        </ul>
        <p v-else-if="loading" class="m-0 text-muted-color">Loading announcements…</p>
        <p v-else-if="!loadError" class="m-0 text-muted-color">No announcements yet.</p>
    </div>
</template>
