# Open source, ArtCraft and WordCraft

This book is about a word processor called WordCraft. Before we meet it, three ideas need a short introduction: what open source is, who makes the program, and how a program like this is built. You do not need to know how to program.

> **Note:** This book is an independent work. It is not an official ArtCraft publication.

## What open source means

Every program is written by people, in a language that the computer can follow. The text they write is called the **source code**. Think of it as the recipe for a cake. You can eat the cake without the recipe, but the recipe shows how the cake was made.

For most programs, the recipe stays private. You get the cake and you cannot see how it was made. In an **open source** program, the recipe is published. Anyone can read it, copy it, change it and share it, inside the rules that the authors choose.

Open source is more than being able to look at the code. The Open Source Initiative says that open source does not mean only access to the source code. Its definition has ten criteria. They include free redistribution, available source code and permission to make modified versions [@osi-osd].

This brings some practical benefits. You can check what a program does. Other people can fix mistakes. If the original group stops, someone else can, in principle, continue the work. None of this depends on asking for a favor, because the permissions are written in the license. We look at licenses below.

## Free software and open source

You will meet two names for similar ideas: **free software** and **open source**. Each has its own origin and its own focus. It is useful to know both. This book does not take a side.

The GNU Project and the Free Software Foundation use the term "free software". Here, "free" speaks about freedom, not about price. Their definition lists four essential freedoms, numbered 0 to 3. You are free to run the program as you wish and for any purpose. You are free to study how it works and change it. You are free to redistribute copies. And you are free to distribute copies of your modified versions [@gnu-free-sw]. For the freedoms to study and to distribute modified versions, access to the source code is a precondition.

The Open Source Initiative (OSI) keeps the Open Source Definition, with the ten criteria mentioned above [@osi-osd]. Its focus is practical: which distribution terms a program needs in order to count as open.

How do the two communities see each other? The GNU page says that open source is "something different", with different values and a different practical definition. It also notes that nearly all open source programs are in fact free [@gnu-free-sw]. So the two lists overlap a lot, but the motivations differ. In this book we say "open source", because WordCraft uses that term to describe itself.

## What a license is

A published program does not belong to everyone automatically. The people who wrote it keep their rights. The **license** says what you may and may not do. It is a text that comes with the program. It works as a list of permissions and conditions.

Three licenses appear in this book. The table is a simple summary to guide your reading. It does not replace the text of each license.

| License | What it allows | What it requires |
| --- | --- | --- |
| MIT | Use, copy, modify, publish, distribute, sublicense and sell copies | Keep the copyright notice and the permission notice in the copies |
| Apache-2.0 | Reproduce, modify, display, sublicense and distribute; includes a patent license | Give a copy of the license, mark changed files, retain copyright, patent, trademark and attribution notices, and include a readable copy of any NOTICE file |
| CC BY-SA 4.0 | Copy, redistribute and adapt, even for commercial use | Give credit, link to the license, say what you changed and share the result under the same or a compatible license when you distribute it |

Now let us look at each one. The **MIT** license is short. It lets you deal with the software "without restriction", including selling copies. It asks that the copyright notice and the permission notice come with the copies. The software comes "as is", without warranties [@osi-mit].

The **Apache-2.0** license is longer. People who contribute grant a copyright license and also a patent license. Both are perpetual, worldwide, free of royalties and irrevocable. The patent license ends for anyone who sues someone and claims that the work infringes a patent. To redistribute, you must give recipients a copy of the license, mark the files you changed with a clear notice, retain copyright, patent, trademark and attribution notices, and include a readable copy of the attribution notices from any NOTICE file shipped with the work [@apache-2]. The license does not give trademark rights, and the work comes without warranties.

The **CC BY-SA 4.0** license is from Creative Commons. It is made for creative works, such as texts. It lets you copy, redistribute and adapt the material, even for commercial use. In return, you must give credit, link to the license, and say whether you made changes. "SA" means *ShareAlike*. If you remix the material, you must share your contribution under the same license or a compatible one when you distribute it [@cc-by-sa-4]. You also may not add restrictions that stop others from doing what the license allows.

> **Note:** This section explains general ideas. It is not legal advice. To decide how to use or license a work, read the full text of the license. If it matters, ask a legal professional.

## ArtCraft and the Craft Apps

**ArtCraft** is the team behind WordCraft. The project's repository describes the Crafting Apps as free, open source creative tools from the ArtCraft team. Each one is written from the start in the Rust language, and each can work on its own [@wc-readme]. The same text welcomes artists of every kind, from people who paint to people who began to draw last week.

The shared rule documents use the name **Craft apps**. They say that the apps are independent creative applications for desktop and web, written in Rust. Each works on its own, but they share libraries, tools and rules [@cc-readme]. This is why WordCraft and its sibling apps follow the same way of working.

The documentation site, Craft Wiki, is run by ArtCraft. It has guides for each app [@wiki-about]. Its site lists guides for each app across areas such as images, video, audio and office tools [@wiki-index]. One of them, ArtCraft Studio, is a desktop app for making images, video, audio and 3D with AI models. It is also open source [@wiki-studio]. It needs an internet connection and an account. WordCraft is a different kind of app: it is an office app.

## What WordCraft is

WordCraft is a word processor. It is a program for writing and designing documents. If you have used a modern word processor, it will feel familiar. It has the ribbon (the strip of tools at the top), styles, tables, track changes, references and mail merge [@wiki-wordcraft]. It opens and saves **.docx** files. It runs on Windows, macOS, Linux, FreeBSD and in a web browser.

![The WordCraft window, with the ribbon at the top](figures/wordcraft-window.png "The WordCraft 0.21.0 window in the light theme, with the Home tab open over The Open Studio Handbook sample document")

It also works with other file types. WordCraft opens and saves .odt, .rtf, .html, .md (Markdown), .tex (LaTeX) and .txt files. It opens older .doc files. It exports PDF files with text you can select [@wiki-wordcraft]. Spelling and everything else work offline, and your documents stay on your computer.

WordCraft has two licenses: **MIT or Apache-2.0, at your option**. The copyright belongs to the ArtCraft Team and the WordCraft contributors [@wc-readme]. The repository holds the full text of both [@wc-license-mit][@wc-license-apache].

What does having both give you? MIT is short and asks for little. Apache-2.0 adds an explicit patent license, as we saw. The person who uses the program can pick the one they prefer.

There is one important limit. The ArtCraft name and logos are trademarks. The open source license does not cover them. They may be used only without changes, and only as part of the repository and WordCraft. Modified versions must remove them [@wc-readme].

## What "alpha version" means

WordCraft is in **alpha**. In general, this means an early stage. The program already does a lot, but it still asks for care.

The project's README estimates that WordCraft is about 60% ready for real work: it covers most menu and ribbon commands, though some documents may not look exactly as they do in other apps [@wc-readme]. Charts that come from Word stay read-only. They are kept when you save, but you cannot edit them yet [@wc-gaps]. The repository also lists what is needed before a beta stage. The list includes tests with real-world .docx files, keeping charts and diagrams through a round trip, closer page layout, a stability check and native printing [@wc-readme].

This leads to practical advice: keep a copy of important files. Here is a simple way to do it.

- Work on a **copy** of an important document, not on the original.
- Save often, and keep backups in another place.
- After you save a .docx file, open it in another program and check that it looks as you expect.
- Before you send something important, check the PDF version too.
- If something breaks, tell the team. Problem reports go to GitHub or Discord.

There is also a recovery feature for unsaved work after a crash. It has its own guide [@wiki-recovery]. But recovery is not a backup. Use it only when nothing else is left.

## What clean-room development is

Sometimes a team wants to build a program that is similar to another one. Then a delicate question appears: where did the knowledge come from? Copying code or files from a closed product is a problem. ArtCraft's answer is **clean-room** development. We can think of it as a "clean room".

The idea is to keep what is *observed* apart from what is *written*. The project rules say to learn only from public sources. These are public specifications, public documentation, papers and books, and behavior descriptions written for this purpose [@cc-cleanroom]. You may learn behavior and ideas. You may not copy another product's code, images, interface text, icons or names, not even in tests. You may follow another program's layout and conventions. But the project must draw or choose every icon, color and font itself.

Roles are also split. An agent session that operates a closed app only writes a description of what it sees. Whoever writes code never operates that app and never reads its installed files. One session cannot hold both roles [@cc-cleanroom]. Code under licenses such as GPL, LGPL and AGPL may not be read or copied either.

Every image, font and test file must be original work or have an accepted license, with its origin recorded in the same change. The WordCraft repository sums it up: it is built from public specifications and observation, and every asset is original or openly licensed [@wc-readme]. The rules also warn that saying code is clean-room is not proof. A reviewer may ask about code that looks like another implementation [@cc-cleanroom].

What does this give the reader of the code? The process leaves a trail of origin for everything that enters the project. This helps keep the program truly open, without third-party material that nobody could share.

## How a change enters the project

Imagine you notice a mistake in WordCraft. How does it get fixed? The path has a few steps, and each step has a reason.

1. **Issue.** This is a public note on GitHub, like a card that describes a problem or an idea. Someone who wants to fix it usually says so in a comment. This way, two people do not do the same work [@wc-agents].
2. **Pull request.** This is a request to accept a change. The person proposes the new text and explains what changed. The rules ask that each request deal with one subject and change nothing that the fix does not need [@cc-pr].
3. **Description.** The request starts by saying what the user gains. It then says what the user saw, the cause, what changed, which test covers it and what was checked. If a check did not run, the request must say so. It must never be shown as passed [@cc-pr].
4. **Automatic tests.** These are programs that check whether the app still behaves as it should. The repository has one command that runs formatting, code analysis, tests, asset checks, layering checks and the web build [@wc-readme]. A bug fix usually comes with a test that fails without the fix, unless the fix is too small to need one [@wc-agents].
5. **Review.** Another person reads the change and comments. The author is expected to answer requests for changes within three days [@cc-pr].
6. **Merge.** This word means "to join". The change becomes part of the main version. In the shared rules, an ordinary change needs the approval of a maintainer. A decision proposal (an RFC) needs approval from a maintainer who is not its author [@cc-rfc0].

There is also a path for bigger decisions that affect several apps. It is called an **RFC**, short for *Request for Comments*. Someone proposes the text. A comment period opens. It is usually three days, or seven days when adding or removing an app or changing the decision process itself. After that, the proposal can be merged with a non-author maintainer's approval if no maintainer objection is left unresolved [@cc-rfc0]. Anyone can comment.

One more detail. The rules also cover contributions made with the help of AI agents. These are welcome, but they follow the same rules [@cc-readme]. Before any step that a new commit cannot undo, such as publishing a release, the agent must ask the person who gave it the task [@wc-agents].

## How to take part without programming

Code is only one part of the work. The shared rules say that anyone can take part. You need no special role, no invitation and no merged change. The easiest way to help, and the one that helps most, is to comment on open proposals. A comment does not need to be technical. It can say "I use this app every day and this would disturb my work", or "I did not understand this part". Questions count too, because they show that the text needs work [@cc-readme].

Here are other ways to help.

- Test WordCraft with your own documents (copies, remember) and report what breaks, on the project's GitHub issues page or on Discord [@wiki-wordcraft].
- Attach the app's log file, `logs/wordcraft.log`, from the log folder next to your preferences [@wc-readme]. After a crash and relaunch, attach the rotated `wordcraft.1.log` instead [@wc-readme].
- Fix typos, broken links and unclear wording. These can enter as ordinary requests [@cc-readme].
- Suggest improvements to the Craft Wiki guides through GitHub. ArtCraft reviews each one before it goes live [@wiki-about].
- Talk with the community on the ArtCraft Discord [@wc-readme].

The log file sits in the following folder on each system [@wc-readme]:

| System | Log folder |
| --- | --- |
| Linux | `$XDG_CONFIG_HOME/wordcraft/logs/` (usually `~/.config/wordcraft/logs/`) |
| macOS | `~/Library/Application Support/WordCraft/logs/` |
| Windows | `%APPDATA%\WordCraft\logs\` |

A note about the Craft Wiki. Its text is, in general, under CC BY-SA 4.0. Anyone who contributes licenses the contribution under these terms and confirms the right to send it. You must be at least 13 years old to edit the wiki or send contributions [@wiki-terms].

## How this book is made

The text is open. It is written in Markdown, a simple text format. WordCraft itself builds the .docx version from these files. Each chapter enters the project as a pull request, with tests. This is the same path you saw in the previous section. The text of the book is under the CC BY-SA 4.0 license. You can copy and adapt it. You must give credit, link to the license, say what you changed and share the result under the same or a compatible license when you distribute it.

This has a practical result. If you find a mistake, a confusing sentence or a fact that is out of date, you can propose a fix in the same way that you propose a change to the program. The book is one example of how open source also works for texts.

## Summary

Open source is software with published code and a license that lets you read, change and share it. WordCraft, from the ArtCraft team, uses MIT or Apache-2.0, at your option. It is in alpha, so keep copies of important files. Changes enter through pull requests with review and automated tests, and usually start from an issue. You can take part without programming.

In the next chapter, we open WordCraft and write a first document.
