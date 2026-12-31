<script>
  // Komponen dan propertinya DIBEKUKAN saat lembar dibuat (untrack + snapshot), supaya tidak ikut kosong ketika
  // closeSheet() mengosongkan ui.sheet; kode yang masih berjalan setelah lembar ditutup (snackbar, "Urungkan") tetap melihat data asli.
  import { untrack } from 'svelte';
  import CatatSheet from '../sheets/CatatSheet.svelte';
  import TxActionSheet from '../sheets/TxActionSheet.svelte';
  import AccountSheet from '../sheets/AccountSheet.svelte';
  import GoalSheet from '../sheets/GoalSheet.svelte';
  import BillSheet from '../sheets/BillSheet.svelte';
  import PinSheet from '../sheets/PinSheet.svelte';
  import ScanStrukHost from '../sheets/ScanStrukHost.svelte';
  import TransferSheet from '../sheets/TransferSheet.svelte';
  import RecurringSheet from '../sheets/RecurringSheet.svelte';

  let { sheet } = $props();
  const registry = { catat: CatatSheet, aksi: TxActionSheet, akun: AccountSheet, goal: GoalSheet, bill: BillSheet, pin: PinSheet, scan: ScanStrukHost, transfer: TransferSheet, recurring: RecurringSheet };
  const Comp = untrack(() => registry[sheet.name]);
  const frozen = untrack(() => $state.snapshot(sheet.props));
</script>

<Comp {...frozen} />
