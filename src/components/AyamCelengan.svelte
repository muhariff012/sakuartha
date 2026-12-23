<script>
  /** Ayam celengan tabungan: karakter detail (jengger, paruh, sayap, ekor
      berlapis, pipi, celah koin di punggung) dengan animasi berulang smooth —
      koin emas meluncur masuk, ayam memantul, sayap mengepak, mata berkedip,
      ekor bergoyang, kilau berkedip. `replay` berubah (mis. total setoran)
      -> animasi diputar ulang. Diam bila pengguna mengatur kurangi gerakan.
      Warna hijau utama #01796F, cocok tema Putih dan Hitam. */
  let { replay = 0, label = 'Ayam celengan tabungan' } = $props();
</script>

{#key replay}
<svg class="ayam" viewBox="0 0 240 190" role="img" aria-label={label}>
  <defs>
    <radialGradient id="ay-body" cx=".38" cy=".3" r=".95">
      <stop offset="0" stop-color="#fffdf6" />
      <stop offset=".6" stop-color="#fff3da" />
      <stop offset="1" stop-color="#f3ddba" />
    </radialGradient>
    <linearGradient id="ay-wing" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#ffedcb" />
      <stop offset="1" stop-color="#f2d5a4" />
    </linearGradient>
    <linearGradient id="ay-tail" x1="0" y1="1" x2="1" y2="0">
      <stop offset="0" stop-color="#01564f" />
      <stop offset="1" stop-color="#02a08d" />
    </linearGradient>
    <radialGradient id="ay-coin" cx=".35" cy=".3" r=".9">
      <stop offset="0" stop-color="#ffe29a" />
      <stop offset=".55" stop-color="#f6c453" />
      <stop offset="1" stop-color="#e09a12" />
    </radialGradient>
    <linearGradient id="ay-comb" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#ff7a72" />
      <stop offset="1" stop-color="#d92d20" />
    </linearGradient>
  </defs>

  <ellipse class="ayam__shadow" cx="122" cy="172" rx="74" ry="10" fill="rgba(1,60,52,.18)" />
  <!-- rumput kecil -->
  <path d="M44 172q3-12 8-14q0 9 3 14M182 172q3-11 8-13q0 8 3 13" fill="none" stroke="#01796F" stroke-width="3" stroke-linecap="round" opacity=".55" />

  <!-- koin yang masuk -->
  <g class="ayam__coin">
    <circle cx="112" cy="30" r="19" fill="url(#ay-coin)" stroke="#c47f06" stroke-width="3.5" />
    <circle cx="112" cy="30" r="12.5" fill="none" stroke="#c47f06" stroke-width="1.8" stroke-dasharray="3 3" />
    <text x="112" y="36" text-anchor="middle" font-size="13" font-weight="800" fill="#8a5a00">Rp</text>
    <ellipse cx="104" cy="21" rx="6" ry="3.4" fill="#ffffff" opacity=".5" transform="rotate(-24 104 21)" />
  </g>

  <g class="ayam__body">
    <!-- ekor berlapis hijau -->
    <g class="ayam__tail">
      <path d="M66 108Q30 96 26 58q22 10 34 30Q44 66 52 40q16 20 20 44Q64 62 76 50q8 26-2 50Z" fill="url(#ay-tail)" />
      <path d="M62 102Q42 90 38 68M66 92Q54 74 56 54" fill="none" stroke="#7fe3c8" stroke-width="3" stroke-linecap="round" opacity=".65" />
    </g>

    <!-- kaki -->
    <path d="M104 158v10M96 168h16M140 158v10M132 168h16" stroke="#f59e0b" stroke-width="4.5" stroke-linecap="round" fill="none" />

    <!-- badan -->
    <ellipse cx="122" cy="116" rx="64" ry="48" fill="url(#ay-body)" stroke="#e3cda3" stroke-width="2.5" />
    <path d="M76 140q46 22 92 0q-8 20-46 22q-38-2-46-22Z" fill="#ffffff" opacity=".45" />

    <!-- celah koin di punggung, jelas -->
    <g transform="rotate(-8 112 72)">
      <rect x="90" y="66" width="44" height="11" rx="5.5" fill="#01796F" />
      <rect x="96" y="69.5" width="32" height="4" rx="2" fill="#01332f" />
    </g>

    <!-- sayap -->
    <g class="ayam__wing">
      <path d="M92 100Q122 84 152 102Q140 138 108 138Q88 126 92 100Z" fill="url(#ay-wing)" stroke="#e3cda3" stroke-width="2.2" />
      <path d="M102 108q22-10 40 2M104 120q18-8 34 0" fill="none" stroke="#dfc08d" stroke-width="3" stroke-linecap="round" />
    </g>

    <!-- kepala -->
    <circle cx="172" cy="74" r="29" fill="url(#ay-body)" stroke="#e3cda3" stroke-width="2.5" />
    <!-- jengger tiga gundukan -->
    <path d="M152 52q-4-16 8-18q3 6 8 7q0-13 12-13q5 5 4 12q10-7 16 2q-6 5-7 11q-22-8-41-1Z" fill="url(#ay-comb)" />
    <!-- paruh atas-bawah -->
    <path d="M196 72l24 7-23 9q-6-8-1-16Z" fill="#f59e0b" />
    <path d="M197 86l15 4-14 6q-4-5-1-10Z" fill="#dd8503" />
    <!-- pial -->
    <path d="M178 98q10 14 3 24q-12-5-10-19q2-8 7-5Z" fill="url(#ay-comb)" />
    <!-- mata + pipi -->
    <g class="ayam__eye">
      <circle cx="178" cy="70" r="5.2" fill="#263238" />
      <circle cx="180" cy="68" r="1.8" fill="#ffffff" />
    </g>
    <path d="M168 60q6-4 12-1" fill="none" stroke="#c9a86a" stroke-width="2.6" stroke-linecap="round" />
    <circle cx="160" cy="86" r="7.5" fill="#ffb3ab" opacity=".85" />
    <circle cx="157" cy="84" r="2.4" fill="#ffffff" opacity=".55" />
  </g>

  <!-- kilau -->
  <path class="ayam__spark s1" d="M54 36l3 7.4 7.4 3-7.4 3-3 7.4-3-7.4-7.4-3 7.4-3Z" fill="#f6c453" />
  <path class="ayam__spark s2" d="M204 30l2.4 6 6 2.4-6 2.4-2.4 6-2.4-6-6-2.4 6-2.4Z" fill="#02a08d" />
  <path class="ayam__spark s3" d="M150 16l2 5 5 2-5 2-2 5-2-5-5-2 5-2Z" fill="#ffd166" />
  <circle class="ayam__spark s2" cx="34" cy="122" r="3.6" fill="#02a08d" opacity=".7" />
</svg>
{/key}

<style>
  .ayam { width: 190px; flex: none; max-width: 52vw; height: auto; display: block; overflow: visible; }
  .ayam__coin, .ayam__body, .ayam__wing, .ayam__tail, .ayam__eye, .ayam__spark, .ayam__shadow {
    transform-box: fill-box; transform-origin: center;
  }
  .ayam__body { transform-origin: 50% 92%; animation: ay-bounce 3.4s ease-in-out infinite; }
  .ayam__shadow { animation: ay-shadow 3.4s ease-in-out infinite; }
  .ayam__coin { animation: ay-coin-in 3.4s cubic-bezier(.45,0,.35,1) infinite; }
  .ayam__wing { transform-origin: 18% 18%; animation: ay-wing 3.4s ease-in-out infinite; }
  .ayam__tail { transform-origin: 92% 88%; animation: ay-tail 3.4s ease-in-out infinite; }
  .ayam__eye { animation: ay-blink 3.4s ease-in-out infinite; }
  .ayam__spark { animation: ay-twinkle 2.6s ease-in-out infinite; }
  .s2 { animation-delay: -.8s; }
  .s3 { animation-delay: -1.6s; }

  @keyframes ay-coin-in {
    0% { transform: translateY(-18px) rotate(-14deg) scaleX(.72); opacity: 0; }
    13% { opacity: 1; }
    30% { transform: translateY(2px) rotate(7deg) scaleX(1); opacity: 1; }
    44% { transform: translateY(20px) rotate(0deg) scale(.9,.72); opacity: 1; }
    54% { transform: translateY(38px) scale(.78,.42); opacity: 1; }
    62%, 100% { transform: translateY(46px) scale(.7,.26); opacity: 0; }
  }
  @keyframes ay-bounce {
    0%, 48%, 74%, 100% { transform: translateY(0) scale(1, 1); }
    57% { transform: translateY(3.5px) scale(1.035, .945); }
    65% { transform: translateY(-6px) scale(.99, 1.025); }
    70% { transform: translateY(-1px) scale(1.01, .99); }
  }
  @keyframes ay-shadow {
    0%, 48%, 74%, 100% { transform: scaleX(1); opacity: 1; }
    57% { transform: scaleX(1.05); opacity: 1; }
    65% { transform: scaleX(.9); opacity: .65; }
  }
  @keyframes ay-wing {
    0%, 50%, 80%, 100% { transform: rotate(0deg); }
    60% { transform: rotate(-11deg); }
    68% { transform: rotate(6deg); }
    74% { transform: rotate(-4deg); }
  }
  @keyframes ay-tail {
    0%, 100% { transform: rotate(0deg); }
    55% { transform: rotate(-3deg); }
    66% { transform: rotate(5deg); }
    76% { transform: rotate(-1.5deg); }
  }
  @keyframes ay-blink {
    0%, 58%, 67%, 100% { transform: scaleY(1); }
    62% { transform: scaleY(.1); }
    84%, 90%, 100% { transform: scaleY(1); }
    87% { transform: scaleY(.1); }
  }
  @keyframes ay-twinkle {
    0%, 100% { transform: scale(.7) rotate(0deg); opacity: .3; }
    50% { transform: scale(1.2) rotate(18deg); opacity: 1; }
  }

  @media (prefers-reduced-motion: reduce) {
    .ayam__coin, .ayam__body, .ayam__wing, .ayam__tail,
    .ayam__eye, .ayam__spark, .ayam__shadow { animation: none; }
    .ayam__coin { transform: translateY(10px); }
  }
</style>
