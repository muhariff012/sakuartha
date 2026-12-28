<script>
  /** Ilustrasi dompet terbuka SakuArtha: kartu hijau #01796F, uang kertas,
      koin emas Rp, jahitan dan kilau. Animasi berulang halus (melayang,
      koin memantul, kartu bergeser, bintang berkedip); diam bila
      pengguna mengatur kurangi gerakan. Tanpa biru, cocok tema Putih/Hitam. */
  let { class: cls = '' } = $props();
</script>

<svg class="dompet-art {cls}" viewBox="0 0 280 212" aria-hidden="true" focusable="false">
  <defs>
    <linearGradient id="dp-body" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#9c6633" />
      <stop offset=".55" stop-color="#7c4c20" />
      <stop offset="1" stop-color="#633b16" />
    </linearGradient>
    <linearGradient id="dp-pocket" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#a9713a" />
      <stop offset="1" stop-color="#7a4a1e" />
    </linearGradient>
    <linearGradient id="dp-card" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#0a9683" />
      <stop offset=".55" stop-color="#01796F" />
      <stop offset="1" stop-color="#01564f" />
    </linearGradient>
    <linearGradient id="dp-note" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#d9f2e4" />
      <stop offset="1" stop-color="#a9dfc2" />
    </linearGradient>
    <radialGradient id="dp-coin" cx=".35" cy=".3" r=".9">
      <stop offset="0" stop-color="#ffe29a" />
      <stop offset=".55" stop-color="#f6c453" />
      <stop offset="1" stop-color="#e09a12" />
    </radialGradient>
    <linearGradient id="dp-shine" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0" />
      <stop offset=".5" stop-color="#ffffff" stop-opacity=".28" />
      <stop offset="1" stop-color="#ffffff" stop-opacity="0" />
    </linearGradient>
  </defs>

  <ellipse class="dp-shadow" cx="140" cy="196" rx="92" ry="10" fill="rgba(1,60,52,.22)" />

  <g class="dp-float">
    <!-- lingkaran latar halus -->
    <circle cx="226" cy="40" r="30" fill="#ffffff" opacity=".13" />
    <circle cx="40" cy="60" r="18" fill="#ffffff" opacity=".1" />

    <!-- uang kertas menyembul -->
    <g class="dp-note">
      <g transform="rotate(-14 92 78)">
        <rect x="48" y="34" width="92" height="54" rx="7" fill="url(#dp-note)" stroke="#01796F" stroke-opacity=".45" stroke-width="2" />
        <rect x="55" y="41" width="78" height="40" rx="5" fill="none" stroke="#01796F" stroke-opacity=".4" stroke-width="1.6" stroke-dasharray="4 3" />
        <circle cx="94" cy="61" r="14" fill="#ffffff" opacity=".75" />
        <text x="94" y="67" text-anchor="middle" font-size="14" font-weight="800" fill="#01796F">Rp</text>
        <circle cx="62" cy="49" r="4" fill="#01796F" opacity=".5" />
        <circle cx="126" cy="73" r="4" fill="#01796F" opacity=".5" />
      </g>
    </g>

    <!-- kartu kedua mint di belakang -->
    <g class="dp-card2">
      <g transform="rotate(9 178 76)">
        <rect x="128" y="40" width="100" height="64" rx="11" fill="#bfe8d8" />
        <rect x="128" y="54" width="100" height="11" fill="#01796F" opacity=".28" />
        <circle cx="150" cy="88" r="9" fill="#f6c453" opacity=".9" />
        <rect x="166" y="84" width="40" height="7" rx="3.5" fill="#01796F" opacity=".45" />
      </g>
    </g>

    <!-- kartu utama hijau #01796F -->
    <g class="dp-card">
      <g transform="rotate(-7 150 82)">
        <rect x="98" y="42" width="108" height="70" rx="12" fill="url(#dp-card)" />
        <rect x="98" y="42" width="108" height="70" rx="12" fill="url(#dp-shine)" class="dp-cardshine" />
        <rect x="98" y="58" width="108" height="12" fill="#ffffff" opacity=".22" />
        <rect x="112" y="78" width="26" height="19" rx="4.5" fill="#ffd166" stroke="#d99a16" stroke-width="1.6" />
        <path d="M112 87.5h26M125 78v19" stroke="#d99a16" stroke-width="1.4" />
        <path d="M186 80q6 6 0 12M192 76q9 10 0 20" fill="none" stroke="#ffffff" stroke-width="2.6" stroke-linecap="round" opacity=".85" />
        <rect x="112" y="102" width="44" height="6" rx="3" fill="#ffffff" opacity=".8" />
        <rect x="162" y="102" width="30" height="6" rx="3" fill="#ffffff" opacity=".5" />
      </g>
    </g>

    <!-- koin kecil mengintip kiri & kanan -->
    <g class="dp-coin dp-coin--a">
      <circle cx="58" cy="76" r="21" fill="url(#dp-coin)" stroke="#c47f06" stroke-width="3.5" />
      <circle cx="58" cy="76" r="14" fill="none" stroke="#c47f06" stroke-width="1.8" stroke-dasharray="3 3" />
      <text x="58" y="82" text-anchor="middle" font-size="13" font-weight="800" fill="#8a5a00">Rp</text>
    </g>
    <g class="dp-coin dp-coin--b">
      <circle cx="228" cy="88" r="16" fill="url(#dp-coin)" stroke="#c47f06" stroke-width="3" />
      <circle cx="228" cy="88" r="10" fill="none" stroke="#c47f06" stroke-width="1.5" stroke-dasharray="2.6 2.6" />
      <text x="228" y="93" text-anchor="middle" font-size="10.5" font-weight="800" fill="#8a5a00">Rp</text>
    </g>

    <!-- badan dompet -->
    <path d="M36 108c0-11 9-20 20-20h168c11 0 20 9 20 20v52c0 16-13 28-28 28H64c-15 0-28-12-28-28z" fill="url(#dp-body)" />
    <path d="M36 108c0-11 9-20 20-20h168c11 0 20 9 20 20v8H36z" fill="#ffffff" opacity=".1" />
    <path d="M48 104h184" stroke="#f3d9b8" stroke-width="3" stroke-dasharray="7 6" stroke-linecap="round" opacity=".85" />
    <!-- kantong depan melengkung -->
    <path d="M36 130c38 15 80 22 122 20 32-1 62-8 86-20v30c0 16-13 28-28 28H64c-15 0-28-12-28-28z" fill="url(#dp-pocket)" />
    <path d="M48 138c34 12 72 17 110 15 27-1 52-6 74-15" fill="none" stroke="#f3d9b8" stroke-width="3" stroke-dasharray="7 6" stroke-linecap="round" opacity=".8" />
    <path d="M52 178h176" stroke="#4a2c0e" stroke-width="3" stroke-linecap="round" opacity=".35" />
    <!-- lidah penutup + kancing emas -->
    <path d="M158 134h64c8 0 14 7 14 15s-6 15-14 15h-64c-9 0-16-7-16-15s7-15 16-15z" fill="#54340f" />
    <path d="M158 134h64c8 0 14 7 14 15s-6 15-14 15h-64c-9 0-16-7-16-15s7-15 16-15z" fill="none" stroke="#f3d9b8" stroke-width="2.4" stroke-dasharray="6 5" opacity=".7" />
    <circle cx="214" cy="149" r="10" fill="url(#dp-coin)" stroke="#c47f06" stroke-width="3" />
    <circle cx="214" cy="149" r="3.6" fill="#8a5a00" />

    <!-- koin besar di depan -->
    <g class="dp-coin dp-coin--big">
      <circle cx="82" cy="162" r="29" fill="url(#dp-coin)" stroke="#c47f06" stroke-width="5" />
      <circle cx="82" cy="162" r="20" fill="none" stroke="#c47f06" stroke-width="2" stroke-dasharray="4 3.4" />
      <text x="82" y="170" text-anchor="middle" font-size="18" font-weight="800" fill="#8a5a00">Rp</text>
      <ellipse cx="70" cy="148" rx="9" ry="5" fill="#ffffff" opacity=".45" transform="rotate(-24 70 148)" />
    </g>

    <!-- kilau bintang -->
    <path class="dp-spark dp-spark--1" d="M248 22l3.4 8.6 8.6 3.4-8.6 3.4L248 46l-3.4-8.6L236 34l8.6-3.4z" fill="#ffd166" />
    <path class="dp-spark dp-spark--2" d="M24 122l2.6 6.4 6.4 2.6-6.4 2.6L24 140l-2.6-6.4L15 131l6.4-2.6z" fill="#ffd166" />
    <path class="dp-spark dp-spark--3" d="M128 14l2.2 5.4 5.4 2.2-5.4 2.2L128 29.2l-2.2-5.4-5.4-2.2 5.4-2.2z" fill="#7fe3c8" />
    <circle class="dp-dot dp-dot--1" cx="258" cy="108" r="4.5" fill="#ffffff" opacity=".6" />
    <circle class="dp-dot dp-dot--2" cx="18" cy="92" r="3.6" fill="#ffffff" opacity=".55" />
  </g>
</svg>

<style>
  .dompet-art { display: block; height: auto; overflow: visible; }
  .dp-float, .dp-note, .dp-card, .dp-card2, .dp-coin, .dp-spark, .dp-dot, .dp-shadow {
    transform-box: fill-box; transform-origin: center;
  }
  .dp-float { animation: dp-float 4.2s ease-in-out infinite; }
  .dp-shadow { animation: dp-shadow 4.2s ease-in-out infinite; }
  .dp-note { animation: dp-note 4.2s ease-in-out infinite; }
  .dp-card { animation: dp-card 4.2s ease-in-out infinite; }
  .dp-card2 { animation: dp-card2 4.2s ease-in-out infinite; }
  .dp-coin--a { animation: dp-bob 2.8s ease-in-out infinite; }
  .dp-coin--b { animation: dp-bob 3.4s ease-in-out -.9s infinite; }
  .dp-coin--big { animation: dp-coinbig 4.2s ease-in-out infinite; }
  .dp-spark { animation: dp-twinkle 2.6s ease-in-out infinite; }
  .dp-spark--2 { animation-delay: -.8s; }
  .dp-spark--3 { animation-delay: -1.6s; }
  .dp-dot { animation: dp-twinkle 3.4s ease-in-out infinite; }
  .dp-dot--2 { animation-delay: -1.2s; }

  @keyframes dp-float {
    0%, 100% { transform: translateY(0) rotate(0deg); }
    50% { transform: translateY(-7px) rotate(-.6deg); }
  }
  @keyframes dp-shadow {
    0%, 100% { transform: scaleX(1); opacity: 1; }
    50% { transform: scaleX(.88); opacity: .65; }
  }
  @keyframes dp-note {
    0%, 100% { transform: translateY(0) rotate(0deg); }
    50% { transform: translateY(-6px) rotate(-2.4deg); }
  }
  @keyframes dp-card {
    0%, 100% { transform: translate(0, 0) rotate(0deg); }
    50% { transform: translate(3px, -8px) rotate(1.6deg); }
  }
  @keyframes dp-card2 {
    0%, 100% { transform: translate(0, 0) rotate(0deg); }
    50% { transform: translate(-2px, -5px) rotate(-1.4deg); }
  }
  @keyframes dp-bob {
    0%, 100% { transform: translateY(0) scaleX(1); }
    30% { transform: translateY(-8px) scaleX(.82); }
    55% { transform: translateY(-10px) scaleX(1); }
    78% { transform: translateY(-3px) scaleX(.9); }
  }
  @keyframes dp-coinbig {
    0%, 100% { transform: translateY(0) rotate(0deg); }
    42% { transform: translateY(-9px) rotate(-5deg); }
    58% { transform: translateY(-11px) rotate(4deg); }
    76% { transform: translateY(-2px) rotate(0deg); }
  }
  @keyframes dp-twinkle {
    0%, 100% { transform: scale(.72) rotate(0deg); opacity: .35; }
    50% { transform: scale(1.18) rotate(18deg); opacity: 1; }
  }

  @media (prefers-reduced-motion: reduce) {
    .dp-float, .dp-shadow, .dp-note, .dp-card, .dp-card2,
    .dp-coin, .dp-spark, .dp-dot { animation: none; }
  }
</style>
