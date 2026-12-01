<script setup lang="ts">
import { onMounted, computed } from 'vue';
import { useSchedulerStore } from '@/stores/scheduler';
import { useI18n } from 'vue-i18n';
import { toast } from '@/kernelsu';

const store = useSchedulerStore();
const { t, locale } = useI18n();

const toggleLanguage = () => {
  const newLang = locale.value === 'zh' ? 'en' : 'zh';
  locale.value = newLang;
  localStorage.setItem('app_lang', newLang);
};

const modes = computed(() => [
  { key: 'fas', name: t('mode_fas'), desc: t('desc_fas'), icon: 'fire', tone: 'violet', hint: 'Gaming' },
  { key: 'performance', name: t('mode_performance'), desc: t('desc_performance'), icon: 'bar-chart-o', tone: 'blue', hint: 'Everyday apps' },
  { key: 'balance', name: t('mode_balance'), desc: t('desc_balance'), icon: 'balance-o', tone: 'teal', hint: 'Balanced' },
  { key: 'powersave', name: t('mode_powersave'), desc: t('desc_powersave'), icon: 'shield-o', tone: 'green', hint: 'Battery' },
]);

const activeMode = computed(() => modes.value.find(mode => mode.key === store.currentMode));

onMounted(() => store.initData());

const handleModeSelect = async (modeKey: string) => {
  if (store.currentMode === modeKey || store.loading) return;
  await store.switchMode(modeKey);
};

const copyQQGroup = async () => {
  try {
    await navigator.clipboard.writeText('1036909137');
    toast(t('copied'));
  } catch {
    toast(t('qq_copy_fallback', { qq: '1036909137' }));
  }
};
</script>

<template>
  <main class="yumi-dashboard">
    <header class="dashboard-header">
      <div class="brand-lockup">
        <div class="brand-mark">Y</div>
        <div>
          <div class="brand-name">Yumi</div>
          <div class="brand-caption">SMART PERFORMANCE</div>
        </div>
      </div>
      <button class="language-button" type="button" @click="toggleLanguage">
        <van-icon name="globe-o" />
        {{ locale === 'zh' ? 'EN' : '中文' }}
      </button>
    </header>

    <section class="hero-panel">
      <div class="hero-orbit orbit-one"></div>
      <div class="hero-orbit orbit-two"></div>
      <div class="hero-copy">
        <span class="eyebrow">{{ t('welcome') }}</span>
        <h1>Make every frame<br /><span>feel effortless.</span></h1>
        <p>Intelligent performance, tuned around the way you use your device.</p>
        <div class="hero-status">
          <span class="status-pulse" :class="{ offline: !store.isDaemonRunning }"></span>
          {{ store.isDaemonRunning ? t('daemon_running') : t('daemon_stopped') }}
          <span class="status-divider">·</span>
          {{ activeMode?.name || t('unknown_mode') }}
        </div>
      </div>
      <div class="hero-symbol"><van-icon name="flash" /></div>
      <div class="hero-bottom">
        <span>ADAPTIVE CONTROL</span>
        <span>YUMI / SYSTEM CORE</span>
      </div>
    </section>

    <section class="section-block">
      <div class="section-heading">
        <div>
          <span class="section-kicker">CONTROL CENTER</span>
          <h2>{{ t('global_mode') }}</h2>
        </div>
        <span class="section-note">{{ t('current_status') }}</span>
      </div>

      <div class="mode-grid">
        <button
          v-for="mode in modes"
          :key="mode.key"
          type="button"
          class="mode-tile"
          :class="['tone-' + mode.tone, { selected: store.currentMode === mode.key }]"
          :aria-pressed="store.currentMode === mode.key"
          :disabled="store.loading"
          @click="handleModeSelect(mode.key)"
        >
          <div class="mode-icon"><van-icon :name="mode.icon" /></div>
          <div class="mode-copy">
            <span class="mode-hint">{{ mode.hint }}</span>
            <strong>{{ mode.name }}</strong>
            <small>{{ mode.desc }}</small>
          </div>
          <van-icon v-if="store.currentMode === mode.key" class="selected-check" name="success" />
          <van-icon v-else class="mode-arrow" name="arrow" />
        </button>
      </div>
    </section>

    <section class="section-block">
      <div class="section-heading">
        <div>
          <span class="section-kicker">YOUR TOOLS</span>
          <h2>{{ t('more_features') }}</h2>
        </div>
      </div>
      <div class="tools-grid">
        <router-link to="/apps" class="tool-tile">
          <span class="tool-icon violet"><van-icon name="apps-o" /></span>
          <span><strong>{{ t('app_management') }}</strong><small>Per-app behavior</small></span>
          <van-icon name="arrow" class="tool-arrow" />
        </router-link>
        <router-link to="/config" class="tool-tile">
          <span class="tool-icon blue"><van-icon name="setting-o" /></span>
          <span><strong>{{ t('detailed_config') }}</strong><small>Fine-tune your setup</small></span>
          <van-icon name="arrow" class="tool-arrow" />
        </router-link>
        <router-link to="/log" class="tool-tile">
          <span class="tool-icon amber"><van-icon name="notes-o" /></span>
          <span><strong>{{ t('view_log') }}</strong><small>Events and diagnostics</small></span>
          <van-icon name="arrow" class="tool-arrow" />
        </router-link>
      </div>
    </section>

    <section class="section-block about-section">
      <div class="section-heading">
        <div>
          <span class="section-kicker">STAY CONNECTED</span>
          <h2>{{ t('about') }}</h2>
        </div>
      </div>
      <div class="community-card">
        <div class="community-icon"><van-icon name="chat-o" /></div>
        <div class="community-copy">
          <strong>{{ t('tg_group') }}</strong>
          <small>{{ t('click_to_join') }}</small>
        </div>
        <a href="https://t.me/+gp4adLJAsXYzMjc1" target="_blank" rel="noreferrer" class="community-action"><van-icon name="arrow" /></a>
      </div>
      <div class="community-card">
        <div class="community-icon github"><van-icon name="cluster-o" /></div>
        <div class="community-copy">
          <strong>{{ t('github_repo') }}</strong>
          <small>{{ t('click_to_view') }}</small>
        </div>
        <a href="https://github.com/Zilibobka228/yumi" target="_blank" rel="noreferrer" class="community-action"><van-icon name="arrow" /></a>
      </div>
      <div class="community-card" role="button" tabindex="0" @click="copyQQGroup" @keydown.enter="copyQQGroup">
        <div class="community-icon qq">Q</div>
        <div class="community-copy">
          <strong>{{ t('qq_group') }}</strong>
          <small>1036909137 · {{ t('click_to_view') }}</small>
        </div>
        <van-icon name="description" class="community-action" />
      </div>
    </section>

    <footer class="dashboard-footer">
      <div class="footer-mark">Y</div>
      <span>Yumi Smart Performance</span>
      <span class="footer-dot">·</span>
      <span>Built for smoothness.</span>
    </footer>
  </main>
</template>

<style scoped>
.yumi-dashboard{--surface:#171923;--surface-high:#202334;--outline:rgba(222,220,255,.11);--muted:#a6a8bd;--ink:#f4f1ff;--violet:#b9a2ff;max-width:980px;margin:0 auto;padding:24px 20px 48px;color:var(--ink);min-height:100vh;box-sizing:border-box}
.dashboard-header{display:flex;align-items:center;justify-content:space-between;margin-bottom:24px}
.brand-lockup{display:flex;align-items:center;gap:12px}.brand-mark,.footer-mark{display:grid;place-items:center;background:linear-gradient(145deg,#c9a9ff,#7454d9);color:#171027;font-size:25px;font-weight:900;border-radius:17px;width:48px;height:48px;box-shadow:0 7px 24px #9872ff3b}.brand-name{font-size:21px;font-weight:750;letter-spacing:-.5px}.brand-caption{font-size:9px;letter-spacing:2px;color:var(--muted);margin-top:3px}
.language-button{border:1px solid var(--outline);background:var(--surface-high);color:var(--ink);border-radius:100px;padding:10px 15px;display:flex;gap:8px;align-items:center;font-weight:650}
.hero-panel{position:relative;overflow:hidden;border-radius:32px;padding:30px 30px 20px;background:linear-gradient(118deg,#2c2350 0%,#282448 48%,#172b4c 100%);border:1px solid #ffffff15;min-height:236px;box-sizing:border-box;box-shadow:0 18px 45px #090a171c}
.hero-copy{position:relative;z-index:2;max-width:510px}.eyebrow,.section-kicker{font-size:10px;font-weight:750;letter-spacing:1.9px;color:#cbbaff}.hero-copy h1{font-size:clamp(29px,5vw,43px);line-height:1.08;letter-spacing:-1.6px;margin:13px 0 10px;font-weight:800}.hero-copy h1 span{color:#c3aaff}.hero-copy p{color:#cbc5e1;font-size:13px;max-width:370px;line-height:1.6;margin:0}.hero-status{display:inline-flex;align-items:center;gap:9px;margin-top:22px;padding:9px 13px;border-radius:100px;background:#ffffff13;border:1px solid #ffffff16;font-size:12px;color:#f2efff}.status-pulse{width:8px;height:8px;background:#72e3a4;border-radius:50%;box-shadow:0 0 0 4px #72e3a425}.status-pulse.offline{background:#ff9b9b;box-shadow:0 0 0 4px #ff9b9b25}.status-divider{opacity:.5}.hero-symbol{position:absolute;right:9%;top:30px;width:190px;height:190px;border-radius:50%;display:grid;place-items:center;font-size:82px;color:#e3d8ff;background:radial-gradient(circle at 35% 30%,#c9aaff66,#9d77ff12 65%,transparent 66%);border:1px solid #d5c1ff22;box-shadow:inset 0 0 50px #c5a5ff12,0 0 75px #a37aff19}.hero-symbol:after{content:"";position:absolute;inset:17px;border:1px solid #d8c6ff20;border-radius:50%}.hero-orbit{position:absolute;border:1px solid #e3d8ff14;border-radius:50%;pointer-events:none}.orbit-one{width:310px;height:310px;right:-65px;top:-85px}.orbit-two{width:410px;height:410px;right:-115px;top:-135px}.hero-bottom{display:flex;justify-content:space-between;margin-top:27px;padding-top:13px;border-top:1px solid #ffffff19;color:#b9b0d7;font-size:9px;letter-spacing:1.5px}
.section-block{margin-top:30px}.section-heading{display:flex;justify-content:space-between;align-items:end;margin:0 2px 14px}.section-heading h2{font-size:22px;letter-spacing:-.5px;margin:5px 0 0;font-weight:750}.section-kicker{color:#a99acb;font-size:9px}.section-note{font-size:11px;color:var(--muted);padding-bottom:3px}
.mode-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px}.mode-tile{min-height:112px;text-align:left;position:relative;display:flex;align-items:center;gap:14px;padding:17px;border:1px solid var(--outline);border-radius:24px;background:var(--surface);color:var(--ink);transition:transform .18s,border-color .18s,background .18s;cursor:pointer}.mode-tile:active{transform:scale(.98)}.mode-tile.selected{border-color:#b49aff88;background:linear-gradient(135deg,#352a55,#24243a);box-shadow:inset 0 0 0 1px #b49aff21,0 8px 26px #8f6aff14}.mode-icon{width:48px;height:48px;flex:none;display:grid;place-items:center;border-radius:17px;font-size:23px;background:#a98aff20;color:#c2aaff}.tone-blue .mode-icon{background:#73aaff1b;color:#8ebeff}.tone-teal .mode-icon{background:#63d8c41b;color:#6edbc9}.tone-green .mode-icon{background:#83d99b1b;color:#8be2a4}.mode-copy{display:flex;flex-direction:column;gap:3px;min-width:0}.mode-hint{font-size:9px;letter-spacing:1px;text-transform:uppercase;color:var(--muted)}.mode-copy strong{font-size:16px;font-weight:750}.mode-copy small{font-size:11px;color:var(--muted);line-height:1.35}.selected-check,.mode-arrow{position:absolute;right:15px;top:15px;color:#c8b3ff;font-size:14px}.mode-arrow{color:#73768c}
.tools-grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px}.tool-tile{min-height:128px;padding:17px;border-radius:23px;background:var(--surface);border:1px solid var(--outline);color:var(--ink);text-decoration:none;display:flex;flex-direction:column;justify-content:space-between;gap:15px;position:relative;transition:transform .18s}.tool-tile:active{transform:scale(.98)}.tool-icon{width:38px;height:38px;border-radius:14px;display:grid;place-items:center;font-size:19px}.tool-icon.violet{background:#a98aff20;color:#c3aaff}.tool-icon.blue{background:#73aaff20;color:#8ebeff}.tool-icon.amber{background:#ffc36a20;color:#ffc36a}.tool-tile strong,.community-copy strong{font-size:13px;font-weight:700;display:block}.tool-tile small,.community-copy small{font-size:10px;color:var(--muted);display:block;margin-top:4px}.tool-arrow{position:absolute;right:15px;bottom:18px;color:#81839a;font-size:12px}
.about-section{margin-top:28px}.community-card{display:flex;align-items:center;gap:13px;padding:13px 15px;background:var(--surface);border:1px solid var(--outline);border-radius:19px;margin-top:9px;min-height:54px}.community-icon{width:38px;height:38px;border-radius:14px;background:#6c4acb28;color:#c2aaff;display:grid;place-items:center;font-size:18px;flex:none}.community-icon.github{background:#ffffff12;color:#e5e3ef}.community-icon.qq{background:#54a9ff20;color:#82c3ff;font-weight:850}.community-copy{flex:1;min-width:0}.community-action{width:34px;height:34px;border-radius:50%;background:#ffffff0b;color:#bcb5d3;display:grid;place-items:center;text-decoration:none;border:0}
.dashboard-footer{display:flex;align-items:center;gap:9px;margin-top:28px;padding:15px 2px 0;border-top:1px solid var(--outline);font-size:10px;color:var(--muted)}.footer-mark{width:22px;height:22px;border-radius:8px;font-size:12px;box-shadow:none}.footer-dot{opacity:.4}
@media(max-width:620px){.yumi-dashboard{padding:18px 15px 36px}.hero-panel{padding:24px 21px 17px;min-height:230px;border-radius:27px}.hero-copy h1{font-size:33px}.hero-symbol{right:-48px;top:56px;width:160px;height:160px;font-size:65px;opacity:.7}.hero-copy{max-width:85%}.hero-bottom{font-size:8px}.mode-grid{gap:9px}.mode-tile{padding:13px;gap:10px;min-height:105px;border-radius:20px}.mode-icon{width:41px;height:41px;border-radius:14px;font-size:20px}.mode-copy strong{font-size:14px}.mode-copy small{font-size:10px}.tools-grid{grid-template-columns:1fr;gap:8px}.tool-tile{min-height:76px;flex-direction:row;align-items:center;justify-content:flex-start;padding:12px 15px}.tool-tile>span:nth-child(2){flex:1}.tool-arrow{position:static;margin-left:auto}.section-block{margin-top:26px}}
@media(prefers-reduced-motion:reduce){.mode-tile,.tool-tile{transition:none}}
</style>
