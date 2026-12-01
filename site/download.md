---
title: "Download DataDeck"
description: "Download DataDeck for Mac. Windows and Linux in preview. Free and open source."
layout: plain
showToc: false
scripts:
  - /js/download.js
---

<div class="dd-dl">
<section class="dl-hero">
<div class="dl-words">
<p class="eyebrow">Free and open source</p>
<h1>Get DataDeck.</h1>
<p class="standfirst">A native app for your Mac. Windows and Linux in preview.</p>
<div class="dl-main">
<a class="btn btn-big" id="dl-primary" href="https://github.com/datasets/datadeck/releases/latest/download/DataDeck-macos-arm64.dmg">Download for Mac</a>
<p class="fine" id="dl-primary-note">Apple silicon · macOS 15 or later · .dmg</p>
</div>
<p class="dl-also">Also for <a href="#windows">Windows</a> and <a href="#linux">Linux</a> · <a href="https://github.com/datasets/datadeck/releases">all releases</a></p>
</div>
<div class="dl-shot"><img src="/img/saved.png" width="1600" height="1012" alt="DataDeck on a Mac: a list of saved links to datasets and charts, each with its source and date."></div>
</section>
<section class="dl-builds">
<a class="build" href="https://github.com/datasets/datadeck/releases/latest/download/DataDeck-macos-arm64.dmg">
<span class="os">Mac</span>
<span class="req">Apple silicon, macOS 15+</span>
<span class="file">DataDeck-macos-arm64.dmg</span>
<span class="get">Download</span>
</a>
<a class="build" href="https://github.com/datasets/datadeck/releases/latest/download/DataDeck-windows-x86_64.zip">
<span class="os">Windows <em>preview</em></span>
<span class="req">Windows 10 or 11, 64-bit</span>
<span class="file">DataDeck-windows-x86_64.zip</span>
<span class="get">Download</span>
</a>
<a class="build" href="https://github.com/datasets/datadeck/releases/latest/download/DataDeck-linux-x86_64.tar.gz">
<span class="os">Linux <em>preview</em></span>
<span class="req">x86_64, glibc 2.35+, Vulkan</span>
<span class="file">DataDeck-linux-x86_64.tar.gz</span>
<span class="get">Download</span>
</a>
</section>
<section class="dl-notes">
<div class="note" id="mac">
<h2>Opening it on a Mac</h2>
<p>Open the disk image and drag DataDeck into Applications. DataDeck isn't signed with Apple yet, so macOS blocks it the first time. The quickest fix, once, in Terminal:</p>
<pre class="cmd">xattr -dr com.apple.quarantine /Applications/DataDeck.app</pre>
<details>
<summary>Or without Terminal</summary>
<ol>
<li>Open DataDeck. When macOS warns you, click <b>Done</b>.</li>
<li>Go to <b>System Settings → Privacy &amp; Security</b>, scroll down, and click <b>Open Anyway</b> next to DataDeck.</li>
<li>Confirm with your password or Touch ID. From then on it opens normally.</li>
</ol>
<p>The Terminal line also fixes “DataDeck is damaged and can't be opened”.</p>
</details>
</div>
<div class="note" id="windows">
<h2>Windows <em>preview</em></h2>
<p>Extract the zip and run <code>DataDeck.exe</code>. If Windows says it protected your PC, click <b>More info</b>, then <b>Run anyway</b>. Smart App Control on Windows 11 blocks unsigned apps for now.</p>
</div>
<div class="note" id="linux">
<h2>Linux <em>preview</em></h2>
<pre class="cmd">tar xzf DataDeck-linux-x86_64.tar.gz
./DataDeck-*-linux-x86_64/datadeck</pre>
<p>Needs Ubuntu 22.04, Debian 12, Fedora 36 or newer, and a graphics driver with Vulkan.</p>
</div>
<div class="note">
<h2>Good to know</h2>
<p>The Windows and Linux builds are newer and less tested. Dragging links in from a browser and keeping your Bluesky password in the keychain are Mac-only for now. Found a problem? <a href="https://github.com/datasets/datadeck/issues">Tell us on GitHub</a>. Checksums and older versions are on the <a href="https://github.com/datasets/datadeck/releases">releases page</a>; to build it yourself, see the <a href="https://github.com/datasets/datadeck#readme">README</a>.</p>
</div>
</section>
</div>
