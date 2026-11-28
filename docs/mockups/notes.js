// Text for index.html: references, direction notes, GPUI checks, critique, recommendation.
window.NOTES = {
  refs: [
    { file: 'raycast.jpg', name: 'Raycast', take: 'one box that is search, command and capture; results as a short ranked list with a preview beside it.', leave: 'the floating translucent window; ours is a full app with a status view behind it.' },
    { file: 'linear.jpg', name: 'Linear', take: 'state shown as a small mark at the start of a line; a quiet sidebar; an activity panel beside the item.', leave: 'the all-grey dark skin that every tool now copies.' },
    { file: 'things.jpg', name: 'Things 3', take: 'calm light surface, generous row rhythm, headings that group work by what to do next.', leave: 'the softness: we need denser rows and numbers.' },
    { file: 'arena.jpg', name: 'Are.na', take: 'a plain grid where the image is the block and the caption is one small line.', leave: 'equal weight for everything; ours needs “needs you” to stand out.' },
    { file: 'zed.jpg', name: 'Zed (built on GPUI)', take: 'what GPUI does well: crisp mono text, 1px rules, flat panels, instant lists.', leave: 'editor density everywhere; cards and charts need more air.' },
    { file: 'typefully.jpg', name: 'Typefully', take: 'composer with platform tabs and a Drafts / Queue list beside it.', leave: 'Plan, Analyze, calendars: the scheduler suite.' },
    { file: 'anti-admin.jpg', name: 'Admin template', anti: true, why: 'KPI card rows, gauges and a heavy sidebar. Numbers without the items behind them. This is the dashboard we are not building.' },
    { file: 'anti-socialtool.jpg', name: 'Social scheduler', anti: true, why: 'Calendar, engagement donuts and promo chrome. Posting should be one key on a card, not a second product.' }
  ],
  dirs: [
    { id: 'a-ledger', name: 'A · Ledger', line: 'One sheet: Mine as a dense ledger on the left, Found beside it, Post in the right column.',
      signature: 'Rows grouped by what needs you, each with a three-square stage mark, a chart thumbnail and a posted count.',
      says: 'Everything is on the page; nothing is hidden behind a click. Closest to the current viewer and DESIGN.md.',
      risk: 'Useful but plain. The critic scored it 5/10 for beauty before thumbnails went in. Found gets a narrow list, which undersells the scrapbook.',
      draws: 'Things (grouping), Zed (mono and rules), the existing viewer.', type: 'IBM Plex Sans and Plex Mono; white, ink, one raspberry accent.' },
    { id: 'b-console', name: 'B · Console', line: 'Mission control: a status board with Review, Live and Posted columns, an inspector on the right, a ⌘K palette.',
      signature: 'The status columns: one dot per stage and a posted count per item, so a column of amber reads as “all waiting on you”.',
      says: 'A control room. The most scalable structure: holds 300 rows, and the inspector doubles as the composer.',
      risk: 'Dark with an amber accent sits close to Linear and Raycast. White charts glare on the dark surface and need a paper mat.',
      draws: 'Linear (state marks, sidebar), Raycast (palette), Zed (panels).', type: 'Geist and Geist Mono; graphite, amber for “needs you”, red for broken.' },
    { id: 'c-wall', name: 'C · Wall', line: 'A pinboard: Mine and Found on one wall of chart-first cards under a sentence that says where things stand.',
      signature: 'The status sentence (“Twelve stories are live. Ten have posts written and none has been posted.”) and a post sheet you edit in the preview.',
      says: 'A scrapbook you enjoy opening. The charts do the work. The critic found it the most attractive (7.5/10).',
      risk: 'About ten items per screen and no scan line. Datasets without charts become text stubs. Masonry has no GPUI primitive and cannot be virtualised.',
      draws: 'Are.na (image grid), print editorial (serif, paper).', type: 'Newsreader, Plex Sans and Plex Mono; warm paper, ink, vermilion.' },
    { id: 'd-triage', name: 'D · Triage deck', rec: 'from critique', line: 'Post is the home: one card at a time with its chart and caption ready. Post, Queue or Skip. One screen only.',
      signature: 'A deck you flick through. Enter posts, the arrow skips, the list is one key away.',
      says: 'The thing to do next is in front of you. Fits the name, and fits the real backlog of nine unposted stories.',
      risk: 'Only works as a home while there is something to post; needs the Mine list behind it for status. Not yet tested against Found.',
      draws: 'The art-director critique; flashcard and inbox-zero tools.', type: 'Shown in the light palette: Newsreader headline, Plex, raspberry.' }
  ],
  gpui: [
    ['Fixed-height rows', 'A, B', 'Fine. <code>uniform_list</code>, already used in <code>src/</code>.'],
    ['Uniform card grid', 'B (Found)', 'Fine as rows of N cards in <code>uniform_list</code>.'],
    ['Masonry wall', 'C', 'No primitive: hand-rolled columns, no virtualisation. Fallback is a uniform grid.'],
    ['Palette, sheet and scrim', 'B, C', 'Buildable with a deferred absolute layer and a solid fill at reduced opacity. No backdrop blur is used.'],
    ['Selection bar on a row', 'A, B', 'Mocked as an inset shadow, which GPUI may not support. Use a 2px child div.'],
    ['Images', 'all', '<code>img()</code> with object-fit is already used. Rounded clipping of an image inside a card is uncertain; cards use small radii and a 1px border so square corners are an acceptable fallback.'],
    ['Search match highlight', 'A, B, C', 'Background highlight needs styled text runs. Fallback is colour only, as in B.'],
    ['Fonts', 'all', 'Bundle TTF or OTF (the mockups load woff2). Plex Mono is already bundled; Plex Sans, Geist or Newsreader would be added, each italic as its own face.'],
    ['Multi-line caption editor', 'all', 'No built-in text area; reuse the existing notes editor.'],
    ['Drop shadows', 'all', 'Plain box shadows only, supported.']
  ],
  crit: '<p>Two independent subagent reviews of the first round: an art director on looks, and a product designer and GPUI engineer on structure. Full notes are in <a href="README.md">README.md</a>.</p>' +
    '<div class="cols two"><div><h3>What they said</h3><ul>' +
    '<li>Too much alert colour: “Copy ready, not posted” repeated nine times in red, so nothing was urgent.</li>' +
    '<li>The charts, the best asset, were missing from Mine in A and B and cropped in C.</li>' +
    '<li>The one-line stage (draft, review, live, posted) breaks on real data: live is per venue and posted is per channel; datasets have no review.</li>' +
    '<li>Counts disagreed between directions, and only one of the 16 broken pages appeared.</li>' +
    '<li>A and B were the same layout in two skins; nothing made Post the home.</li>' +
    '<li>Composer gaps: per-channel text, approval, alt text, outbox, failure states; X counts a link as 23 characters.</li>' +
    '<li>C’s masonry is the one real GPUI problem.</li></ul></div>' +
    '<div><h3>What changed</h3><ul>' +
    '<li>Rows are grouped by reason, said once in the group heading; red is kept for broken pages.</li>' +
    '<li>Chart thumbnails in A’s rows; charts shown whole on a mat in B and C.</li>' +
    '<li>Stage split in two: Review and Live marks, plus a Posted count (0/6). Datasets show a dash where a stage does not apply.</li>' +
    '<li>Counts made consistent; the 404 pages are their own group of 16.</li>' +
    '<li>B lost its hero numbers and sidebar glyphs and went down to two accents. C’s sheet is edited in the preview.</li>' +
    '<li>Direction D added: the Post-first deck the art director asked for.</li></ul>' +
    '<h3>Not applied</h3><ul><li>Dropping C. The engineer would; the art director rated it highest. It stays so you can choose.</li>' +
    '<li>Empty, capture-in-progress, posted, outbox and failure states are not mocked yet. They follow the pick.</li>' +
    '<li>Search stays different in each direction (two columns, palette, filtered wall) so you can compare.</li></ul></div></div>',
  reco: '<p style="margin-top:0"><b>Build a blend on B’s structure in a light palette.</b> Mine is B’s status board (Review, Live, Posted columns, groups by what needs you, inspector on the right) with A’s chart thumbnails in the rows. Found is a uniform grid of C’s chart-first cards. Search is B’s ⌘K palette, which also captures a pasted link. Post lives in the inspector, and D’s triage deck is the home screen whenever something is waiting to be posted, under C’s status sentence. Use the light paper palette with one accent rather than dark: your charts are drawn on white and sit naturally on paper, it continues the viewer’s look, and it avoids the dark dev-tool look that both reviewers called generic. Everything in the blend is a fixed-height list, a uniform grid or a side panel, so it is straightforward in GPUI. Colours and type stay provisional until <span class="mono">docs/brand.md</span> lands.</p>',
  decisions: '<ol><li><b>Direction.</b> Recommended: the blend above (B’s structure, A’s rows, C’s cards and sentence, D as home). Alternatives: B as drawn, or A as drawn if you want the least change.</li>' +
    '<li><b>Light or dark.</b> Recommended: light first, dark later as a theme. Pick dark if the site’s brand goes dark.</li>' +
    '<li><b>Is the triage deck the home?</b> Recommended: yes while anything is waiting to be posted, otherwise open on Mine.</li></ol>' +
    '<p>After the pick: one combined mockup of the chosen blend with the missing states, then DESIGN.md.</p>'
};
