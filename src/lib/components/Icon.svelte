<script lang="ts" module>
// Icônes symboliques dessinées dans l'esprit d'Adwaita (16 px, trait).
const paths = {
  sidebar: '<rect x="1.75" y="2.75" width="12.5" height="10.5" rx="2"/><path d="M6 3v10"/>',
  previous: '<path d="M10 3.5 5.5 8l4.5 4.5"/>',
  next: '<path d="M6 3.5 10.5 8 6 12.5"/>',
  refresh: '<path d="M13.25 8a5.25 5.25 0 1 1-1.54-3.71"/><path d="M13.25 2.5v3h-3"/>',
  close: '<path d="m4 4 8 8M12 4l-8 8"/>',
  add: '<path d="M8 3v10M3 8h10"/>',
  "chevron-down": '<path d="m4 6 4 4 4-4"/>',
  video: '<rect x="1.75" y="4.25" width="8.5" height="7.5" rx="1.75"/><path d="m10.25 7 4-2.25v6.5l-4-2.25"/>',
  location:
    '<path d="M8 14.25s4.75-4.3 4.75-7.75a4.75 4.75 0 0 0-9.5 0c0 3.45 4.75 7.75 4.75 7.75Z"/><circle cx="8" cy="6.5" r="1.6"/>',
  edit: '<path d="M10.25 2.75 13.25 5.75 6 13H3v-3Z"/><path d="m8.75 4.25 3 3"/>',
  trash: '<path d="M2.75 4.25h10.5M6.25 4V2.75h3.5V4M4 4.25l.75 9h6.5l.75-9"/>',
  external: '<path d="M9 2.75h4.25V7M13 3 7.5 8.5"/><path d="M11.25 9.5v3.75h-8.5v-8.5H6.5"/>',
  calendar:
    '<rect x="1.75" y="2.75" width="12.5" height="11.5" rx="2"/><path d="M1.75 6.25h12.5M5 1.5v2.5M11 1.5v2.5"/>',
  search: '<circle cx="7" cy="7" r="4.75"/><path d="m10.5 10.5 3.5 3.5"/>',
  pin: '<path d="M8 14.25s4.75-4.3 4.75-7.75a4.75 4.75 0 0 0-9.5 0c0 3.45 4.75 7.75 4.75 7.75Z"/>',
  home: '<path d="M2.5 7.25 8 2.75l5.5 4.5V13.25h-11Z"/><path d="M6.5 13.25v-3.5h3v3.5"/>',
  building:
    '<rect x="3" y="2.25" width="10" height="11.5" rx="1"/><path d="M6 5h1M9 5h1M6 7.75h1M9 7.75h1M7 13.75v-2.5h2v2.5"/>',
  preferences:
    '<path d="M2.25 4.75h5.5M11.75 4.75h2M2.25 11.25h2M8.25 11.25h5.5"/><circle cx="9.75" cy="4.75" r="1.75"/><circle cx="6.25" cy="11.25" r="1.75"/>',
  account: '<circle cx="8" cy="5.5" r="2.75"/><path d="M2.75 14a5.25 5.25 0 0 1 10.5 0"/>',
  // Météo.
  "wx-sun":
    '<circle cx="8" cy="8" r="2.75"/><path d="M8 1.75v1.5M8 12.75v1.5M1.75 8h1.5M12.75 8h1.5M3.6 3.6l1 1M11.4 11.4l1 1M3.6 12.4l1-1M11.4 4.6l1-1"/>',
  "wx-partly":
    '<path d="M5.75 1.75v1M1.75 5.75h1M2.9 2.9l.7.7M8.6 2.9l-.7.7"/><path d="M8.1 5.1a2.6 2.6 0 0 0-4.5 2.4"/><path d="M6.25 13.75a2.4 2.4 0 0 1-.3-4.78 3.4 3.4 0 0 1 6.5-.67 2.7 2.7 0 0 1 .05 5.45Z"/>',
  "wx-cloud": '<path d="M4.5 12.75a2.75 2.75 0 0 1-.35-5.48 3.9 3.9 0 0 1 7.45-.77 3.1 3.1 0 0 1 .15 6.25Z"/>',
  "wx-fog": '<path d="M2.5 5h11M1.75 8h12.5M2.5 11h11"/>',
  "wx-wind": '<path d="M1.75 6.25h8.5a2 2 0 1 0-2-2M1.75 9.25h10.5a2 2 0 1 1-2 2M1.75 12.25h4.5"/>',
  "wx-rain":
    '<path d="M4.5 10.25a2.75 2.75 0 0 1-.35-5.48 3.9 3.9 0 0 1 7.45-.77 3.1 3.1 0 0 1 .15 6.25Z"/><path d="m5.75 12.25-.75 2M8.5 12.25l-.75 2M11.25 12.25l-.75 2"/>',
  "wx-snow":
    '<path d="M4.5 10.25a2.75 2.75 0 0 1-.35-5.48 3.9 3.9 0 0 1 7.45-.77 3.1 3.1 0 0 1 .15 6.25Z"/><path d="M5.5 13h.01M8 14.25h.01M10.5 13h.01"/>',
  "wx-storm":
    '<path d="M4.5 10.25a2.75 2.75 0 0 1-.35-5.48 3.9 3.9 0 0 1 7.45-.77 3.1 3.1 0 0 1 .15 6.25Z"/><path d="m8.75 10.75-1.5 2.25h2l-1.5 2.25"/>',
} as const;

export type IconName = keyof typeof paths;
</script>

<script lang="ts">
interface Props {
  name: IconName;
  size?: number;
}

const { name, size = 16 }: Props = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 16 16"
  fill="none"
  stroke="currentColor"
  stroke-width="1.5"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {@html paths[name]}
</svg>

<style>
  svg {
    flex: none;
  }
</style>
