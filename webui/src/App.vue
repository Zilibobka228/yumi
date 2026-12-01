<script setup lang="ts">
</script>

<template>
  <van-config-provider>
    <router-view />
  </van-config-provider>
</template>

<style>
:root {
  color-scheme: dark;
  --md-bg: #10121c;
  --md-surface: #171923;
  --md-surface-high: #202334;
  --md-outline: rgba(222, 220, 255, .12);
  --md-text: #f4f1ff;
  --md-muted: #a6a8bd;
  --md-primary: #b9a2ff;
  --md-radius-card: 24px;
  font-family: Inter, "Roboto", "Noto Sans", -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  background: var(--md-bg);
}
* { box-sizing: border-box; }
html, body, #app { margin: 0; min-height: 100%; background: var(--md-bg); }
body { color: var(--md-text); -webkit-font-smoothing: antialiased; }
button, input, textarea, select { font: inherit; }
::selection { color: #171027; background: #c3aaff; }

/* Shared Material 3 Expressive surfaces for secondary screens. */
.van-nav-bar { background: var(--md-bg) !important; }
.van-nav-bar:after { border-color: var(--md-outline) !important; }
.van-nav-bar__title, .van-nav-bar .van-icon { color: var(--md-text) !important; }
.van-search { background: var(--md-bg) !important; }
.van-search__content { background: var(--md-surface-high) !important; border-radius: 18px !important; }
.van-field__control { color: var(--md-text) !important; }
.van-cell, .van-cell-group { background: var(--md-surface) !important; color: var(--md-text) !important; }
.van-cell:after { border-color: var(--md-outline) !important; }
.van-cell__label, .van-cell__value { color: var(--md-muted) !important; }
.van-cell-group--inset { border-radius: 20px !important; overflow: hidden; }
.van-collapse-item__content { background: var(--md-surface-high) !important; color: var(--md-text) !important; }
.van-collapse-item__title { background: var(--md-surface) !important; color: var(--md-text) !important; }
.van-popup, .van-action-sheet { background: var(--md-surface-high) !important; color: var(--md-text) !important; }
.van-action-sheet__item, .van-action-sheet__cancel { background: var(--md-surface-high) !important; color: var(--md-text) !important; }
.van-dialog { background: var(--md-surface-high) !important; color: var(--md-text) !important; border-radius: 26px !important; }
.van-dialog__message, .van-dialog__header { color: var(--md-text) !important; }
.van-empty__description { color: var(--md-muted) !important; }
.van-loading__text { color: var(--md-muted) !important; }
a { color: inherit; }
</style>
