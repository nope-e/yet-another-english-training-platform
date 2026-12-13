<script setup lang="ts">
import { RouterView } from 'vue-router'
import AuthDialog from '@/components/auth/AuthDialog.vue'
</script>

<template>
  <RouterView />
  <AuthDialog />
</template>
