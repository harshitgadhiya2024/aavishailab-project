---
kind: blog
slug: remote-access-tools-anydesk-risk
title: AnyDesk, TeamViewer and friends: how to control remote access tools on work laptops
excerpt: Remote access apps are useful for IT support and a favourite of phone scammers. Here is how to decide which one your company uses, and stop the rest from running.
category: Application control
tags: remote access, anydesk, teamviewer, application control, scams
author: Harshit Patel
cover: /images/blog/remote-access-hero.jpg
thumbnail: /images/blog/remote-access-thumb.jpg
seo_title: How to Block AnyDesk and Remote Access Apps at Work
seo_description: Why remote access tools like AnyDesk are a risk on company laptops, and how to allow one approved tool while blocking the rest.
published: 2026-12-16
---
A caller says they are from the bank, or from "Microsoft support", and asks the employee to install a small app so they can "fix the problem". Two minutes later a stranger is controlling a company laptop.

Remote access tools such as AnyDesk and TeamViewer are legitimate software. That is exactly why they are so useful to scammers: they are signed, trusted by antivirus, and installed in seconds.

## The risk in plain terms

Once a remote session is open, the other person can see the screen, move the mouse, open files and use any website the employee is signed in to. Nothing malicious is installed, so antivirus has nothing to flag.

It is not only scams. An employee might also install a remote access tool to reach their work laptop from home, outside any company control.

## Pick one approved tool

Your IT support probably needs remote access. Choose **one** tool, set it up with company accounts, and write down who may use it. Every other remote access app is then, by definition, unapproved.

## Block the rest on every device

With [application control](/platform/application-control), you can stop specific desktop apps from launching:

1. **Check what is already installed.** The agent reports installed applications from each device, so you can see which remote access tools are already out there before you block anything.
2. **Block by name or from the inventory.** Pick the apps you do not allow. The rule applies on Mac, Windows and Linux.
3. **Scope it.** Apply the block to everyone, or leave your IT team out of it.
4. **Watch the attempts.** Every blocked launch is logged with the employee and device, so you can follow up when someone tries.

The [block desktop applications guide](/knowledge-hub/block-desktop-applications) has the exact steps.

## Tell people why

A block with no explanation feels like distrust. A short note works better: "If anyone ever asks you to install a remote access app, hang up and call IT. We have blocked these apps so a scammer cannot talk you into it."

## Also worth blocking

The same approach works for other software you do not want on work laptops, such as torrent clients or personal VPN apps. VPN clients and their installers are blocked by default by [VPN control](/platform/vpn-control).
