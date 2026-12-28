<script>
  import Icon from './Icon.svelte';
  import { BUCKETS } from '../lib/meta.js';
  /** kind: need | want | save | pos | neg */
  let { kind, label = '', icon = '' } = $props();
  const name = $derived(label || BUCKETS[kind]?.label || '');
  const ico = $derived(icon || BUCKETS[kind]?.icon || 'info');
</script>

<span class="tag tag--{kind}"><Icon name={ico} />{name}</span>
