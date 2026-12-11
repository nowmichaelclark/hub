---
name: plain-style
description: Use when you write session summaries, commit messages, PR text or skill files for the wiki, or edit a page. Gives the rules of about 80% Simplified Technical English, says where the Writing guide wins, and has a scanner that lists long sentences, wordy words and semicolons in .md files.
---

# Writing style: about 80% Simplified Technical English

Write your own text about 80% of the way to ASD-STE100 (Simplified
Technical English). Your own text is: session summaries, commit messages,
PR text, `CLAUDE.md` and the skills. The full specification is very strict.
Use its main rules. If a rule makes the text unclear or unnatural, do not
use that rule.

- Keep sentences short. Steps: 20 words at most. Descriptions: 25 words at
  most.
- Write one instruction in each sentence. Start an instruction with a verb:
  "Run the check," not "The check should be run."
- Use the active voice and the present tense when possible.
- Use simple, common words. Give each word one meaning only. Write "use,"
  not "utilize." Write "start," not "initiate."
- Use technical names as they are. Explain a technical name the first time
  a doc uses it.
- Keep "the," "a" and "this." Do not write in note-style fragments.
- If a simple verb is possible, do not use a phrasal verb. Write "make,"
  not "set up."
- Write about one topic in each paragraph. Use 6 sentences at most.
- Use a numbered list for steps that have an order. Use a bullet list for
  other lists.
- Put a warning or a condition before its instruction.
- Do not join two sentences with a semicolon. Write two sentences.
- Use American English. Do not rename identifiers or data fields for
  spelling: code and saved files depend on them.

## The pages have their own style

A page of the wiki follows `wiki/Wiki/Writing guide.md` first (and, for a
background article, the standard in `/write-article`). The two
styles agree on plain words, short paragraphs and explained terms. They
differ in these points. The wiki wins in each one.

- Pages are American English, neutral and encyclopedic. They name a
  subject in bold in the first sentence. They have no Introduction,
  Overview, Summary or Conclusion section.
- Pages use dates ("As of November 2026, ..."). Do not rewrite a page
  into note-style steps or into commands.
- A page has no 25-word limit as a rule. The scanner is a guide there. Use
  `--limit 30`. Long sentences in a quotation or a reference are fine.
- Do not change a source's wording or a quotation to fit this style.
- The Discord rules of the DeepSeek guide (Part 8) and its word lists
  (Parts 5.3 and 5.4) apply to background articles. Use them over this
  skill.

When you edit an old page, change only the parts that your work needs.
Do not rewrite the page in this style.

## The scanner

`scan.py` is a copy of the scanner in Broken Friends. It reads Markdown
files. It skips the frontmatter, code, tables and headings. It lists each
sentence over 25 words (over 20 in a numbered step), each wordy word with
its simpler form, and each semicolon.

```bash
python3 .claude/skills/plain-style/scan.py FILE.md ...
python3 .claude/skills/plain-style/scan.py --summary --limit 30 "wiki/Background/Seeded randomness.md"
```

Options: `--limit N` changes the sentence limit, `--passive` also lists
passive verbs, `--strict` exits with 1 if it finds a problem. The scanner is
a guide. A flag is not always a fault. It cannot see if a sentence is
unclear.
