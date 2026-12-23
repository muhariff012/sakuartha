<script>
  import Icon from './Icon.svelte';
  /** kind: info | warning | danger */
  let { kind = 'info', title, children, role = 'status' } = $props();
  const icon = $derived(kind === 'danger' ? 'alert' : kind === 'warning' ? 'warn' : 'info');
</script>

<div class="banner" class:banner--warning={kind === 'warning'} class:banner--danger={kind === 'danger'} {role}>
  <Icon name={icon} />
  <div class="banner__text"><div class="banner__title">{title}</div>{@render children?.()}</div>
</div>
