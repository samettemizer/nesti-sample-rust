<script setup>
import { useAuth } from '@/composables/useAuth';
import { ref } from 'vue';

const { user, updateProfile } = useAuth();

const name = ref(user.value?.name ?? '');
const saving = ref(false);
const saved = ref(false);
const nameError = ref('');
const error = ref('');

async function submit() {
    saving.value = true;
    saved.value = false;
    nameError.value = '';
    error.value = '';
    try {
        await updateProfile(name.value);
        name.value = user.value.name;
        saved.value = true;
    } catch (exc) {
        nameError.value = exc.errors?.name?.[0] ?? '';
        if (!nameError.value) error.value = exc.message;
    } finally {
        saving.value = false;
    }
}
</script>

<template>
    <Card>
        <template #title>Profile</template>
        <template #content>
            <form class="flex flex-col items-start gap-4" novalidate @submit.prevent="submit">
                <Message v-if="saved" severity="success">Your name has been updated.</Message>
                <Message v-if="error" severity="error">{{ error }}</Message>

                <div class="flex flex-col gap-2 w-full md:w-[30rem]">
                    <label for="name" class="font-medium">Name</label>
                    <InputText id="name" v-model="name" autocomplete="name" :invalid="Boolean(nameError)" :aria-describedby="nameError ? 'name-error' : undefined" />
                    <div v-if="nameError" id="name-error" data-testid="name-error">
                        <Message severity="error" variant="simple">{{ nameError }}</Message>
                    </div>
                </div>

                <Button type="submit" :disabled="saving">Save</Button>
            </form>
        </template>
    </Card>
</template>
