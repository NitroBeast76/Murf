---
title: Murf
hide:
  - toc
---

<div class="murf-hero">
  <img class="murf-hero__logo" src="assets/murf.png" alt="Murf logo">
  <h1>Your wallpaper changes. Your desktop follows.</h1>
  <p>Murf generates a Material You palette from your wallpaper with Matugen, then applies it to your Windows apps and reloads them live.</p>

  <div class="murf-picker">
    <span class="murf-picker__label" id="murf-picker-label">Pick a wallpaper and watch these docs follow</span>
    <div class="murf-swatches" role="group" aria-labelledby="murf-picker-label">
      <button class="murf-swatch" data-palette="amber" aria-pressed="true" aria-label="Amber wallpaper" title="Amber"></button>
      <button class="murf-swatch" data-palette="tide" aria-pressed="false" aria-label="Tide wallpaper" title="Tide"></button>
      <button class="murf-swatch" data-palette="dusk" aria-pressed="false" aria-label="Dusk wallpaper" title="Dusk"></button>
      <button class="murf-swatch" data-palette="nebula" aria-pressed="false" aria-label="Nebula wallpaper" title="Nebula"></button>
    </div>
  </div>

  <div class="murf-badges">
    <a href="https://github.com/NitroBeast76/Murf">
      <img src="https://img.shields.io/github/stars/NitroBeast76/Murf?style=for-the-badge&color=D69E36&label=STARS" alt="GitHub stars">
    </a>
    <a href="https://github.com/NitroBeast76/Murf/releases">
      <img src="https://img.shields.io/github/v/release/NitroBeast76/Murf?style=for-the-badge&color=8E8D70&label=LATEST%20RELEASE" alt="Latest release">
    </a>
    <a href="https://github.com/NitroBeast76/Murf/issues">
      <img src="https://img.shields.io/github/issues/NitroBeast76/Murf?style=for-the-badge&color=657286&label=ISSUES" alt="GitHub issues">
    </a>
    <img src="https://img.shields.io/badge/Platform-Windows%2011-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 11">
    <img src="https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
    <img src="https://img.shields.io/badge/Powered%20by-Matugen-8E8D70?style=for-the-badge" alt="Matugen">
  </div>
</div>

## The desktop, reimagined

<figure class="murf-shot">
  <img src="assets/showcase/desktop.png" alt="A Windows desktop themed by Murf" loading="lazy">
</figure>

<div class="murf-duo">
  <figure class="murf-shot">
    <img src="assets/showcase/terminal.png" alt="Terminal using the generated palette" loading="lazy">
  </figure>
  <figure class="murf-shot">
    <img src="assets/showcase/yasb-glazewm.png" alt="YASB bar and GlazeWM using the generated palette" loading="lazy">
  </figure>
</div>

## How it works

<ol class="murf-flow">
  <li><strong>Your wallpaper changes</strong><br>Murf detects the new image and passes it to Matugen.</li>
  <li><strong>Your palette follows</strong><br>Matugen generates a Material You palette from it.</li>
  <li><strong>Your desktop morphs</strong><br>Adapters apply the palette and reload each app live.</li>
</ol>

<figure class="murf-shot">
  <img src="assets/demos/wallpaper-morph.gif" alt="Murf recoloring a desktop after a wallpaper change" loading="lazy">
</figure>

## Explore the docs

<div class="murf-grid">
  <a href="getting-started/" class="murf-card">
    <h3>🚀 Getting started</h3>
    <p>Download Murf, give it a permanent home, and enable startup.</p>
  </a>
  <a href="configuration/" class="murf-card">
    <h3>⚙️ Configuration</h3>
    <p>Learn about <code>murf.toml</code>, custom paths, and adjusting morph speeds.</p>
  </a>
  <a href="adapters/" class="murf-card">
    <h3>🧩 Adapters</h3>
    <p>See which applications are supported and how they handle live reloads.</p>
  </a>
  <a href="themes/" class="murf-card">
    <h3>🎨 Themes</h3>
    <p>Understand how Material You and Matugen generate dynamic color palettes.</p>
  </a>
</div>

## Features

| Feature | Description |
|---|---|
| 🎨 **Instant morphing** | Detects wallpaper changes and applies the resulting palette automatically. |
| 🛡️ **Transactional apply** | Uses a transactional journal to restore files to their previous state if an application fails during theming. |
| ⚡ **Zero-config start** | Automatically discovers supported applications using standard installation paths. |
| 🔄 **Live reloads** | Refreshes supported applications without unnecessarily disrupting your desktop layout. |
| ⌨️ **Global hotkey** | Press `Ctrl + Alt + M` to force an immediate theme re-apply. |
| 🖥️ **System integration** | Can update Windows accent colors and light/dark mode alongside application themes. |
| 🧩 **Modular adapters** | Applications can be enabled, disabled, or individually controlled. Missing applications are simply skipped. |

## Philosophy

Murf exists because desktop customization should be more than a collection of disconnected configuration files.

A wallpaper is often the visual foundation of a desktop. Yet the applications surrounding it traditionally require manual work to maintain a coherent appearance.

Murf closes that gap.

It brings wallpaper-driven color generation and application theming into one automated workflow, allowing the desktop to adapt naturally as its visual identity changes.

**Less configuration maintenance. More actual customization.**

> Spend your time making your desktop beautiful, not making twelve applications agree on what beautiful means.

<div class="murf-close">
  <div class="murf-strip" aria-hidden="true"></div>
  <p><strong>Murf</strong></p>
  <p><em>One wallpaper. One palette. An entire desktop.</em></p>
</div>