export const ICONS = {
  clock: '<circle cx="12" cy="13" r="8"></circle><path d="M12 9v4l3 2M9 2h6"></path>',
  calendar:
    '<rect x="3" y="5" width="18" height="16" rx="2"></rect><path d="M3 10h18M8 3v4M16 3v4"></path>',
  reports: '<path d="M4 20V10M10 20V4M16 20v-7M22 20H2"></path>',
  projects:
    '<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"></path>',
  settings:
    '<circle cx="12" cy="12" r="3"></circle><path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M4.9 19.1 7 17M17 7l2.1-2.1"></path>',
  moon: '<path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z"></path>',
  tag: '<path d="M20.6 13.4 13.4 20.6a2 2 0 0 1-2.8 0L3 13V3h10l7.6 7.6a2 2 0 0 1 0 2.8z"></path><circle cx="7.5" cy="7.5" r="1.5"></circle>',
  trash: '<path d="M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14"></path>',
  play: '<path d="M7 4v16l13-8z" fill="currentColor" stroke="none"></path>',
  edit: '<path d="M4 20h4L19 9l-4-4L4 16z"></path>',
  chevron: '<path d="m6 9 6 6 6-6"></path>',
  prev: '<path d="m15 6-6 6 6 6"></path>',
  next: '<path d="m9 6 6 6-6 6"></path>',
  list: '<path d="M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01"></path>',
  folder:
    '<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"></path>',
  layers: '<path d="m12 3 9 5-9 5-9-5z"></path><path d="m3 13 9 5 9-5"></path>',
  dollar: '<path d="M12 1v22M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6"></path>',
  download: '<path d="M12 3v12m0 0-4-4m4 4 4-4M4 21h16"></path>',
  close: '<path d="M6 6l12 12M18 6 6 18"></path>',
} as const;

export type IconName = keyof typeof ICONS;
