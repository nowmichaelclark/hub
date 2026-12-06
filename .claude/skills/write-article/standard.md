# The standard of a background article

A finished background article meets this standard. It is the reader-facing
part of `wiki/Wiki/DeepSeek article guide.md` (Parts 2 to 6 and 8), in short.
That guide is the full text. If its rules for the finished article change,
change this file too. Read the guide itself only when this file does not
answer a question.

## Sources

- Wikipedia and other wikis are a map, never a source. Do not cite them or
  their copies and mirrors. Do not credit a fact that you read there to
  another source.
- Good sources: reviews, scholarly books and papers, standard textbooks,
  official documentation and specifications, universities, museums,
  government bodies, and established news and science outlets.
- Never cite forums, Reddit, Q&A sites, personal blogs, content farms,
  AI-made pages, preprint servers, ResearchGate or Academia.edu uploads,
  student work, stores or tour sellers.
- A paywalled paper supports only its abstract. Course notes support only
  basic definitions.
- No source carries more than about a third of the facts. All pages of one
  website count as one source. Use at most two encyclopedia entries, for
  definitions and basic dates only.
- The subject's own pages give plain facts (dates, specifications). Their
  claims of quality or speed are attributed: "The company says ...".
- Awards, records and "firsts" need two sources, or are attributed.
- Figures that change carry the date of their source. Where sources
  disagree, give both and say who gives each.

## References

- Cite only what you read on that page. Use the page's normal public URL:
  no tracking codes, no `#` part, no mobile, AMP or staging copies. Cite a
  paper at the publisher or `https://doi.org/`.
- Give a DOI or an ISBN only if the page shows it.
- The author is who wrote that page. Never write "Staff" or "Staff Writer".
- Formats (leave out what you do not have; up to three authors, then
  "et al."):
  - Web: `Author (Month Day, Year). ["Title"](URL). *Site*. Retrieved Month Day, Year.`
  - No author: `["Title"](URL). *Site*. Month Day, Year. Retrieved Month Day, Year.`
  - Book: `Surname, Given name (Year). [*Title*](URL). Publisher. ISBN {number}.`
  - Journal: `Surname, G.; Surname, G. (Year). ["Title"](URL). *Journal*. Volume (Issue): pages. doi:{DOI}.`

## Citations

- Type `[1]` as plain text, right after the punctuation: `... in 1932.[3]`.
  Never put three side by side.
- Two citations side by side mean that each source states the whole
  sentence. If a sentence joins facts from two sources, put each citation
  after its part.
- The lead has no citations. Everything in it is in the body and cited
  there.
- Cite consecutive sentences from one source once, after the last one. No
  paragraph ends with an uncited sentence.
- Number by first use in the body. Each work appears once in References.

## Layout

In this order: `# Title`, a `---` rule with a blank line on each side, an
optional italic hatnote in a blockquote, the lead, an optional infobox, a
bold **Contents** list (only for four or more sections), the body sections,
See also, References.

- **Title:** the subject's usual English name, in sentence case.
- **Lead:** no heading. The first sentence says what the subject is, with
  its name in bold. If it belongs to a field, name the field ("In signal
  processing, ..."). The lead summarizes the body in fresh words: one or two
  paragraphs, or three for a long article.
- **Infobox:** a two-column table after the lead, 4 to 10 rows. Each value
  is also in the body. Leave out a row that you cannot fill.
- **Contents:** a plain list with numbers as text (`- 1 History`,
  `  - 1.1 Early work`), no links, References included.
- **Sections:** `##` and `###`, short noun phrases in sentence case. No
  Introduction, Overview, Summary, Conclusion, "Significance" or "Impact"
  sections. Each section has at least one paragraph of two or more
  sentences.
- **Usual sections** for the types that this wiki has most:
  - Concept or theory: Definition; History; Principles; Applications.
  - Science topic: Discovery; Mechanism; Occurrence; Uses; Research.
  - Product or technology: History; Design; Versions; Reception.
  - For another type, read Part 6 of the guide.

## Style

- Neutral, formal and plain, for a newcomer. No "I", "we" or "you", no
  questions, no advice. Explain each technical term the first time.
- Every sentence is in your own words and about the subject. Never reuse
  more than five words in a row from a source, apart from names and terms.
- Attribute opinions to a named person or body. Add no analysis or
  prediction of your own. Claims keep the strength of their source.
- No puffery ("groundbreaking"), editorializing ("notably"), vague
  attribution ("experts say"), loaded verbs ("claimed") or relative time
  ("recently": write "As of 2026, ...").
- No AI patterns: "plays a pivotal role", a tacked-on ", highlighting ...",
  "not only ... but also", "Overall, ...", chains of "Moreover", tics such
  as delve, tapestry, intricate, robust, seamless, crucial, testament.
- Prose, not bullets. Paragraphs of two to seven sentences. No
  "respectively". Every date, figure and name is the same wherever it
  appears.
- Technical subjects: explain an idea in words before a formula. Write a
  formula in plain text in backticks (`E = mc^2`), and say what each letter
  means.

## Discord Markdown

- Never use HTML, images, Mermaid or other diagrams, footnotes, anchor
  links, emoji, math markup, box-drawing characters, or headings below
  `###`. Put web links only in References. Put no text above the title.
- Wiki links (`[[shown text|Background/Page title]]`) are welcome in the
  body and in See also: the export turns them into plain text
  (`_tools/discord.py`). See "Links between pages" below.
- A `---` right under a line of text makes it a heading. Leave blank lines.
- A table cell has no line break and no `|`. Use semicolons.
- Tables only for real tabular data, five columns at most, with an italic
  caption above that cites the source. A chart is plain text in a
  ```` ```text ```` block, under 60 characters wide, with a caption.
- American English. Dates like "November 14, 1994". Numbers zero to nine in
  words. Metric units first, with a US conversion: "12 kilometers (7 mi)".
  Straight quotation marks. Bold only the subject in the first sentence,
  the infobox and the Contents label.

`python3 _tools/check.py` finds most Discord problems.

## Links between pages

Mikey wants the wiki linked like Wikipedia (2026-12-06).

- Link the first mention in the body of each subject that has a page.
  Link it once, not at every mention. Never link a page that does not
  exist, and match the case of the file name.
- See also lists 2 to 5 related pages that exist and that the body does
  not already link. Leave it out if there are none.
- A background article links only to other background articles. A
  project page links to the background articles that it uses, and to
  related project pages.
- `wiki/Map.md` groups every page by subject. The link pass of the
  conductor (`/cycle`) keeps it and adds the links back to a new page.
