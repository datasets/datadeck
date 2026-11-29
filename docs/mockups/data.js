// Shared data for the three deck mockups.
// Mine: real rows from ~/src/datasets/factory (publications.csv, inventory/datasets-repos.csv,
// releases/*/PROMOTION.md, releases/QUEUE.md), read 2026-11-28.
// Found: illustrative sample captures (the real inbox is empty); hosts and file names are real.
// stage: 0 draft, 1 review, 2 live, 3 posted. "posted" is 0 of 6 channels for every story today.
window.DD = {
  today: '2026-11-28',
  counts: { stories: 14, storiesLive: 12, copyReady: 10, posted: 0, review: 2, repos: 168, core: 141, broken: 16, found: 6, need: 28 },
  mine: [
    { kind: 'story', slug: 'arctic-sea-ice', title: 'The 20 lowest Arctic sea ice minimums all came after 2006, and 2026 was another of them', short: 'Arctic sea ice minimums', stage: 2, venue: 'datahub.io/blog', date: '2026-11-15', age: '13d', img: 'img/mine/arctic-sea-ice.jpg', tasks: 1, channels: 6, attn: 'Copy ready, not posted', repo: 'datasets/factory' },
    { kind: 'story', slug: 'ev-market-vs-tesla', title: "Electric car sales grew 20% in 2025. Tesla's deliveries fell 8.6%", short: 'EV market vs Tesla', stage: 2, venue: 'datahub.io/blog', date: '2026-11-15', age: '13d', img: 'img/mine/ev-market-vs-tesla.jpg', tasks: 1, channels: 6, attn: 'Copy ready, not posted', repo: 'datasets/factory' },
    { kind: 'story', slug: 'heat-deaths', title: 'From 1999 to 2024, nearly twice as many US death certificates listed cold as heat', short: 'Heat and cold deaths', stage: 2, venue: 'datahub.io/blog', date: '2026-11-15', age: '13d', img: 'img/mine/heat-deaths.jpg', tasks: 1, channels: 6, attn: 'Copy ready, not posted', repo: 'datasets/factory' },
    { kind: 'story', slug: 'junior-dev-hiring', title: 'Young software developers have seen the biggest employment fall in ADP payroll data', short: 'Junior developer hiring', stage: 2, venue: 'datahub.io/blog', date: '2026-11-15', age: '13d', img: 'img/mine/junior-dev-hiring.jpg', tasks: 1, channels: 6, attn: 'Copy ready, not posted', repo: 'datasets/factory' },
    { kind: 'story', slug: 'china-co2-peak', title: "China's fossil CO2 emissions are projected to fall 0.9% in 2026, but it is too early to call a peak", short: 'China CO2 peak', stage: 2, venue: 'datahub.io/blog', date: '2026-11-14', age: '14d', img: 'img/mine/china-co2-peak.jpg', tasks: 2, channels: 6, attn: 'Copy ready, not posted', repo: 'datasets/factory' },
    { kind: 'story', slug: 'us-inflation-components', title: 'Energy accounts for almost all of the rise in US inflation since February, from 2.4% to 3.7%', short: 'US inflation components', stage: 2, venue: 'datahub.io/blog', date: '2026-11-13', age: '15d', img: 'img/mine/us-inflation-components.jpg', tasks: 1, channels: 6, attn: 'Copy ready, not posted', repo: 'datasets/factory' },
    { kind: 'story', slug: 'us-measles-2026', title: 'US measles cases reach 5,182 so far in 2026, the most in a year since 1991', short: 'US measles 2026', stage: 2, venue: 'datahub.io/blog', date: '2026-11-12', age: '16d', img: 'img/mine/us-measles-2026.jpg', tasks: 2, channels: 6, attn: 'Copy ready, not posted', repo: 'datasets/factory' },
    { kind: 'story', slug: 'birth-rates', title: 'Birth rates are below replacement in most of the world, and still falling', short: 'Birth rates', stage: 2, venue: 'datahub.io/blog', date: '2026-11-08', age: '20d', img: 'img/mine/birth-rates.jpg', tasks: 0, channels: 6, attn: 'Copy ready, not posted', repo: 'datasets/factory' },
    { kind: 'story', slug: 'solar-overtakes-wind', title: 'Solar overtook wind in 2025; together they made up almost all the net growth in world electricity generation', short: 'Solar overtakes wind', stage: 2, venue: 'datahub.io/blog', date: '2026-11-07', age: '21d', img: 'img/mine/solar-overtakes-wind.jpg', tasks: 0, channels: 6, attn: 'Copy ready, not posted', repo: 'datasets/factory' },
    { kind: 'story', slug: 'heat-quiet-killer', title: 'Heat Is the Quiet Killer', short: 'Heat Is the Quiet Killer', stage: 1, venue: 'flowershow drafts', date: '2026-10-10', age: '7w', img: '', tasks: 0, channels: 0, attn: 'In review for 7 weeks', repo: 'datasets/datapressr' },
    { kind: 'story', slug: 'keeling-curve', title: 'The Keeling Curve', short: 'The Keeling Curve', stage: 2, venue: 'datapressr.datahub.io', date: '2026-10-10', age: '7w', img: '', tasks: 0, channels: 0, attn: 'Live on site, draft on DataHub', repo: 'datasets/datapressr' },
    { kind: 'story', slug: 'oil-prices', title: "WTI Went Negative. Brent Didn't.", short: "WTI Went Negative. Brent Didn't.", stage: 2, venue: 'datapressr.datahub.io', date: '2026-10-10', age: '7w', img: '', tasks: 0, channels: 0, attn: 'Live on site, draft on DataHub', repo: 'datasets/datapressr' },
    { kind: 'dataset', slug: 's-and-p-500-companies', title: 'S&P 500 companies', short: 'S&P 500 companies', stage: 2, venue: 'datahub.io/core', date: '2026-10-09', age: '7w', img: '', tasks: 0, channels: 0, attn: 'DataHub page returns 404', repo: 'datasets/s-and-p-500-companies', broken: true },
    { kind: 'dataset', slug: 'oil-prices', title: 'Oil prices', short: 'Oil prices', desc: 'Brent crude and WTI oil prices from US EIA', stage: 2, venue: 'datahub.io/core', date: '2026-10-11', age: '7w', img: '', tasks: 0, channels: 0, attn: '', repo: 'datasets/oil-prices' },
    { kind: 'dataset', slug: 'airport-codes', title: 'Airport codes', short: 'Airport codes', desc: 'Airport codes, locations and other information around the world', stage: 2, venue: 'datahub.io/core', date: '2026-10-11', age: '7w', img: '', tasks: 0, channels: 0, attn: '', repo: 'datasets/airport-codes' },
    { kind: 'dataset', slug: 'natural-gas', title: 'Natural gas prices', short: 'Natural gas prices', desc: 'Natural gas prices including Henry Hub', stage: 2, venue: 'datahub.io/core', date: '2026-10-08', age: '7w', img: '', tasks: 0, channels: 0, attn: '', repo: 'datasets/natural-gas' },
    { kind: 'dataset', slug: 'exchange-rates', title: 'Exchange rates', short: 'Exchange rates', desc: 'Foreign exchange rates from US Federal Reserve', stage: 2, venue: 'datahub.io/core', date: '2026-10-06', age: '8w', img: '', tasks: 0, channels: 0, attn: '', repo: 'datasets/exchange-rates' },
    { kind: 'dataset', slug: 'house-prices-global', title: 'House prices, global', short: 'House prices, global', desc: 'Residential property price statistics from different countries', stage: 2, venue: 'datahub.io/core', date: '2026-10-05', age: '8w', img: '', tasks: 0, channels: 0, attn: '', repo: 'datasets/house-prices-global' },
    { kind: 'dataset', slug: 'gold-prices', title: 'Gold prices', short: 'Gold prices', desc: 'Gold prices data package', stage: 2, venue: 'datahub.io/core', date: '2026-10-04', age: '8w', img: '', tasks: 0, channels: 0, attn: '', repo: 'datasets/gold-prices' },
    { kind: 'dataset', slug: 'co2-ppm', title: 'CO2 PPM', short: 'CO2 PPM', desc: 'Trends in atmospheric carbon dioxide', stage: 2, venue: 'datahub.io/core', date: '2026-10-01', age: '8w', img: '', tasks: 0, channels: 0, attn: '', repo: 'datasets/co2-ppm' },
    { kind: 'dataset', slug: 'country-codes', title: 'Country codes', short: 'Country codes', desc: 'ISO 3166, ITU, FIFA and other country codes', stage: 2, venue: 'datahub.io/core', date: '2026-10-01', age: '8w', img: '', tasks: 0, channels: 0, attn: '', repo: 'datasets/country-codes' }
  ],
  found: [
    { title: 'Global temperature time series', host: 'datahub.io', kind: 'dataset', files: ['annual.csv', 'monthly.csv'], note: 'Compare annual and monthly anomalies.', date: '2026-11-24', time: '16:36', age: '4d', img: 'img/found/global-temp.jpg' },
    { title: 'Temperature change since 1850', host: 'ourworldindata.org', kind: 'chart', files: ['temperature-anomaly.csv'], note: 'Reference chart for the pre-industrial baseline.', date: '2026-11-23', time: '10:24', age: '5d', img: 'img/found/owid-temperature.jpg' },
    { title: 'Palmer penguins', host: 'allisonhorst.github.io', kind: 'dataset', files: ['penguins.csv', 'penguins_raw.csv'], note: 'Field measurements from three Antarctic islands.', date: '2026-11-21', time: '15:12', age: '1w', img: 'img/found/penguins.jpg' },
    { title: 'Carbon dioxide emissions', host: 'ourworldindata.org', kind: 'chart', files: ['annual-co2-emissions-per-country.csv'], note: 'Historical emissions by country.', date: '2026-11-18', time: '12:40', age: '10d', img: 'img/found/owid-co2.jpg' },
    { title: 'Atmospheric carbon dioxide', host: 'datahub.io', kind: 'dataset', files: ['co2-mm-mlo.csv', 'co2-annmean-mlo.csv'], note: 'Monthly observations at Mauna Loa.', date: '2026-11-16', time: '18:09', age: '12d', img: 'img/found/co2-ppm.jpg' },
    { title: 'Gapminder data', host: 'www.gapminder.org', kind: 'page', files: [], note: 'Find comparable social and economic indicators.', date: '2026-11-13', time: '14:52', age: '2w', img: 'img/found/gapminder.jpg' }
  ],
  // Real prepared copy from factory/releases/arctic-sea-ice/PROMOTION.md (approve: and posted: both empty).
  post: {
    slug: 'arctic-sea-ice',
    link: 'datahub.io/blog/arctic-sea-ice',
    img: 'img/mine/arctic-sea-ice.jpg',
    x: 'Arctic sea ice minimum 2026: 4.60 million km² on 12 September, tied for 10th lowest in 48 years of satellite records (NSIDC). All 20 of the lowest minimums came in 2007 to 2026. The 2026 winter maximum is tied with 2025’s for the lowest. Data: ',
    bluesky: 'The Arctic’s 2026 sea ice minimum was 4.60 million km², reached on 12 September, tied for 10th lowest in 48 years of satellite records according to NSIDC. All 20 of the lowest minimums came in 2007 to 2026.',
    channels: [
      { id: 'x', name: 'X', state: 'draft', on: true },
      { id: 'bluesky', name: 'Bluesky', state: 'draft', on: true },
      { id: 'discord', name: 'Discord', state: 'draft', on: false },
      { id: 'reddit', name: 'Reddit', state: 'draft', on: false },
      { id: 'datahub', name: 'DataHub', state: 'new', on: false }
    ]
  }
};
window.DD.q = 'co2';
window.DD.hits = function () {
  var re = /co2|carbon|keeling/i;
  return {
    mine: DD.mine.filter(function (m) { return re.test(m.title + ' ' + m.slug + ' ' + (m.desc || '')); }),
    found: DD.found.filter(function (f) { return re.test(f.title + ' ' + f.files.join(' ')); })
  };
};
// ?s=1|2|3 shows a single screen at 1280x800 for screenshots.
window.DD.screen = function () {
  var s = new URLSearchParams(location.search).get('s');
  if (!s) return;
  document.documentElement.classList.add('shot');
  document.querySelectorAll('[data-screen]').forEach(function (el) {
    if (el.getAttribute('data-screen') !== s) el.style.display = 'none';
  });
  document.querySelectorAll('.cap').forEach(function (el) { el.style.display = 'none'; });
};
