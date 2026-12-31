<script>
  let { name, size = '', label = '' } = $props();
</script>

<svg class="icon {size}" aria-hidden={label ? undefined : 'true'} role={label ? 'img' : undefined} aria-label={label || undefined} focusable="false"><use href={'#i-' + name} /></svg>
