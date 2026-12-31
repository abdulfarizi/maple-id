// M-ID's words, colours and links for the Heddle-style section on the homepage.
// A line break in a heading is written as \n. Change the wording here; the design stays the same.
export const CONFIG = {
  brand: {
    name: 'M-ID',
    title: 'M-ID · one link for every handle',
    description: 'Your game IDs, socials and contact on one link and QR code.',
  },

  colors: {
    accent: '#ff6a3d',           // the light in every illustration and the wide panel
    hot: '#ffe3d6',              // the brightest highlights
    ground: '#0b0a0d',           // the background of the section
  },

  nav: [],

  links: {
    start: { label: 'Claim my ID', href: '/' },
    demo: { label: 'Explore cards', href: '/explore' },
    finalStart: { label: 'Claim my ID', href: '/' },
    finalDemo: { label: 'Open my Studio', href: '/studio' },
  },

  hero: {
    title: 'Your handles, one link.',
    lead: 'Your game IDs, streams and socials, on one card that looks like you.',
    // the values that ride the thread: [messy, put right]
    records: [['maple fox', 'Maple Fox'], ['ML 123456789', 'Mobile Legends ID'], ['roblox_name', 'Roblox'], ['discord.gg/x', 'Discord'], ['@mystream', 'Twitch'], ['tiktok.com/@fox', 'TikTok'], ['+60 12 345 6789', 'WhatsApp'], ['maplefox', 'M-ID link'], ['1 visit', '1,384 visits']],
  },

  how: {
    title: 'Set it up once.',
    more: 'Four steps from sign-up to shared.',
    // Four steps, in the order the machine shows them. `tags` float beside it: [name, count].
    steps: [
      { name: 'Add', line: 'Paste your game IDs, socials and links once.', tags: [['Game IDs', 3], ['Socials', 6], ['Links', 2]] },
      { name: 'Style', line: 'Pick a theme and a frame, and it looks like you.', tags: [['Themes', 12], ['Frames', 8], ['Layouts', 4]] },
      { name: 'Share', line: 'Friends tap once to copy, follow or save you.', tags: [['Copies', 1840]] },
      { name: 'Grow', line: 'Watch visits and likes climb in your Studio.', tags: [['Visits', 13840]] },
    ],
    // One record in the corner: as it is typed, once it is put right, and what the last step adds.
    record: { raw: ['maple fox', 'ml 123456789', 'live'], clean: ['Maple Fox', 'Mobile Legends', 'Live'], joined: '1,384 visits' },
  },

  features: {
    title: 'Everything your fans ask for.',
    more: 'One card, always up to date.',
    merge: { title: 'One card for every handle', line: 'Four spellings of your name become one link.', from: ['maple fox', 'Maple F.', 'maplefox_', 'MAPLE FOX'], to: 'maplefox', note: 'Handles' },
    versions: { title: 'Change your links anytime', line: 'Old links keep working.', note: 'Version', dates: ['28 Oct', '2 Nov', '9 Nov', '16 Nov', '21 Nov', '27 Nov', '3 Dec', 'Today'] },
    sources: { title: 'Plug in what you use', line: 'Games, socials, shops and streams.', note: 'Connected' },
    access: { title: 'Private stays private', line: 'Show your number only to people you choose.', note: 'Phone', secret: '+60 12-345 6789' },
    live: { title: 'Live, to the second', line: 'Visits and likes update as they happen.', note: 'Visits per minute', rate: 48 },
  },

  // {n} is the number that counts up. The figures are placeholders until real numbers are wired in.
  scale: { title: '{n} million visits a month,', more: 'all on one link.', number: 1.4, perDay: 46000, counter: 'Visits so far today' },

  close: { title: 'Bring your handles.', more: 'Your link is ready in a minute.' },

  footer: { note: '© 2026 M-ID' },
}
