<script>
  let { name, size = 20 } = $props();
  const paths = {
    heart: 'M12 21 4 13.200C1.500 10.600 1.700 6.600 4.400 4.700 6.800 3 10 3.600 12 6c2-2.400 5.200-3 7.600-1.300 2.700 1.900 2.900 5.900.400 8.500z',
    shuffle: 'M16 3h5v5h-2V6.400l-4.500 4.500-1.400-1.400L17.600 5H16zM3 6.400 4.400 5 9 9.600 7.600 11zM19 16h2v5h-5v-2h1.600l-4.500-4.500 1.400-1.400 4.500 4.500zM3 17.600 17.600 3 19 4.400 4.400 19z',
    repeat: 'M7 6h10v3l4-4-4-4v3H5v7h2zm10 12H7v-3l-4 4 4 4v-3h12v-7h-2z',
    queue: 'M3 5h13v2H3zm0 5h13v2H3zm0 5h8v2H3zm12-1 6 4-6 4z',
    mix: 'M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 7a3 3 0 1 1 0 6 3 3 0 0 1 0-6z',
    settings: 'M3 6h10v2H3zm14-2h2v6h-2zm2 2h2v2h-2zM3 16h4v2H3zm6-2h2v6H9zm2 2h10v2H11z',
    plus: 'M11 5h2v6h6v2h-6v6h-2v-6H5v-2h6z',
    stats: 'M4 20V10h4v10zm6 0V4h4v16zm6 0v-7h4v7z',
    moon: 'M20 14.500A8.500 8.500 0 0 1 9.500 4 8.500 8.500 0 1 0 20 14.500z',
    screen: 'M3 4h18v13H3zm2 2v9h14V6zm3 13h8v2H8z',
    home: 'M3 11 12 3l9 8v10h-6v-6H9v6H3z',
    lyrics: 'M4 5h16v2H4zm0 6h11v2H4zm0 6h14v2H4z',
    search: 'M10.500 3a7.500 7.500 0 0 1 5.960 12.050l4.750 4.750-1.410 1.410-4.750-4.750A7.500 7.500 0 1 1 10.500 3zm0 2a5.500 5.500 0 1 0 0 11 5.500 5.500 0 0 0 0-11z',
    play: 'M7 4.500v15l13-7.500z',
    pause: 'M6 4h4v16H6zm8 0h4v16h-4z',
    next: 'M5 5v14l10-7zm11 0h3v14h-3z',
    prev: 'M19 5v14L9 12zM5 5h3v14H5z',
    expand: 'M4 4h6v2H6v4H4zm10 0h6v6h-2V6h-4zM4 14h2v4h4v2H4zm14 0h2v6h-6v-2h4z',
    close: 'm6 4.600 6 6 6-6L19.400 6l-6 6 6 6-1.400 1.400-6-6-6 6L4.600 18l6-6-6-6z'
  };
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d={paths[name]} /></svg>
