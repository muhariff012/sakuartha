<script>
  import Icon from './Icon.svelte';
  import { digitsOf, groupDigits } from '../lib/format.js';
  let { value = $bindable(0), id, label = 'Jumlah', error = '', autofocus = false } = $props();
  let text = $state(value ? groupDigits(String(value)) : '');
  function oninput(e) {
    const d = digitsOf(e.currentTarget.value).replace(/^0+/, '').slice(0, 15); // 15 digit < batas aman JavaScript
    text = groupDigits(d); e.currentTarget.value = text; value = d ? Number(d) : 0;
  }
  function focusOnMount(node) { if (autofocus) node.focus(); }
</script>

<div class="field">
  <label class="field__label" for={id}>{label}</label>
  <div class="amount">
    <span class="amount__cur">Rp</span>
    <input {id} class="amount__input" inputmode="numeric" autocomplete="off" placeholder="0" value={text} {oninput} aria-invalid={error ? 'true' : undefined} aria-describedby={error ? id + '-err' : undefined} use:focusOnMount />
  </div>
  {#if error}<span class="err" id={id + '-err'}><Icon name="alert" size="icon--sm" />{error}</span>{/if}
</div>
