export default {
  compilerOptions: { runes: true },
  // Lembar dibuat ulang tiap dibuka, jadi nilai awal prop sebagai nilai awal formulir memang disengaja.
  onwarn(warning, handler) { if (warning.code === 'state_referenced_locally') return; handler(warning); },
};
