<h1 align="center">Enb Series Standalone - Post-Processing Injector for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-3fb950?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Enb Series Standalone, DirectX post-processing, shader presets, retro game graphics</i></p>

<p align="center"><img src="./assets/cover.png" alt="Enb Series Standalone on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Setup Button</h2>

<p align="center">
  <a href="https://polinaarora.github.io/enb-series-standalone/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A modder and self-taught graphics tinkerer who has been running Enb Series Standalone on an old DX9 back catalogue for about six years. The work ranges from quick colour grading passes to full shader stacks for fan patches and personal replay projects.

## Opening question

> Q: What does a normal session with Enb Series Standalone look like for you?

Most evenings start by dropping the injector files next to the game executable and checking whether the overlay comes up. From there I live in the in-game editor, nudging tonemapping and bloom while watching the scene in real time. It is a short loop: change a value, look, change it again.

## On the workflow

> Q: How do you start a new project in Enb Series Standalone?

I copy a known-good preset into the game folder first, then trim it down. The enbseries.ini file is where the real decisions happen, so I disable whole effect groups there before touching anything in the GUI. Starting from a stripped config keeps me from chasing problems I did not cause.

> Q: What does the middle of a working session look like?
​
Lots of time in the shader editor panel, toggling individual passes on and off to see what each one actually contributes. I keep a scratch folder of screenshots and flip between them. When something looks wrong I check the effect log first, because a failed compile there explains most of the weirdness.

> Q: How do you finish and hand off a preset?
​
I save the final ini, bundle the shader files and any textures into one archive, and write a short note about which effects are enabled. Before that I run the preset on a clean game folder to confirm it does not depend on leftovers from my own setup.

## Hot takes

| Topic | Hot take |
|---|---|
| Bloom | overrated in most presets |
| Tonemapping | worth learning early |
| Ambient occlusion | best kept at defaults |
| Shader order | matters more than values |
| Preset sharing | always test on a clean folder |

## Closing question

> Q: What would you tell someone starting with Enb Series Standalone today?

Keep a pristine copy of the game directory and a separate folder for your preset files from day one. That single habit has saved me more reinstalls than any setting. Then learn the enbseries.ini structure before you touch the shader editor.

## Notes

Enb Series Standalone is a third-party injection tool for DirectX games. Game titles, engines, and related trademarks belong to their respective owners. Behaviour can differ between game versions and graphics drivers.

<!-- m:5f506fe4b1 -->
