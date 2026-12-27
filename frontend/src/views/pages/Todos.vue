<script setup>
import { api } from '@/service/api';
import { onMounted, ref } from 'vue';

const todos = ref([]);
const title = ref('');
const loading = ref(true);
const loaded = ref(false);
const adding = ref(false);
const saving = ref(new Set());
const titleError = ref('');
const error = ref('');

async function load() {
    try {
        const result = await api.get('/todos');
        todos.value = result.data;
        loaded.value = true;
    } catch (exc) {
        error.value = exc.message;
    } finally {
        loading.value = false;
    }
}

async function add() {
    if (adding.value || loading.value) return;
    adding.value = true;
    titleError.value = '';
    error.value = '';
    try {
        const result = await api.post('/todos', { title: title.value });
        todos.value.push(result.data);
        title.value = '';
    } catch (exc) {
        const message = exc.errors?.title?.[0];
        if (message) titleError.value = message;
        else error.value = exc.message;
    } finally {
        adding.value = false;
    }
}

async function setDone(todo, done) {
    const previous = todo.done;
    todo.done = done;
    saving.value.add(todo.id);
    error.value = '';
    try {
        const result = await api.patch(`/todos/${todo.id}`, { done });
        todo.done = result.data.done;
    } catch (exc) {
        todo.done = previous;
        error.value = exc.message;
    } finally {
        saving.value.delete(todo.id);
    }
}

onMounted(load);
</script>

<template>
    <Card>
        <template #title>To-dos</template>
        <template #content>
            <Message v-if="error" severity="error" class="mb-4">{{ error }}</Message>

            <p v-if="loading">Loading to-dos...</p>
            <p v-else-if="loaded && !todos.length">No to-dos yet.</p>
            <ul v-else class="list-none p-0 m-0 flex flex-col gap-3" data-testid="todo-list">
                <li v-for="todo in todos" :key="todo.id" class="flex items-center gap-2">
                    <Checkbox :modelValue="todo.done" binary :inputId="`todo-${todo.id}`" :disabled="saving.has(todo.id)" @update:modelValue="setDone(todo, $event)" />
                    <label :for="`todo-${todo.id}`" class="break-words min-w-0">{{ todo.title }}</label>
                </li>
            </ul>

            <form class="mt-6 flex flex-col gap-2" novalidate @submit.prevent="add">
                <label for="todo-title">New to-do</label>
                <div class="flex flex-wrap items-center gap-2">
                    <InputText id="todo-title" v-model="title" autocomplete="off" :invalid="!!titleError" :aria-describedby="titleError ? 'todo-title-error' : undefined" />
                    <Button type="submit" :disabled="adding || loading">Add</Button>
                    <div v-if="titleError" id="todo-title-error">
                        <Message severity="error">{{ titleError }}</Message>
                    </div>
                </div>
            </form>
        </template>
    </Card>
</template>
