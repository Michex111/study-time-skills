# Formatting for everything the user reads

Shared by every Study Time skill. Apply it to every reply that explains, summarises, answers, plans or reports. The aim is a page that is easy to scan and easy to stay focused on.

## 1. Heading sizes

Use Markdown heading levels to give three clear text sizes. Never skip a level and never use bold text in place of a heading.

| Level | Write it as | Use it for | How many |
|---|---|---|---|
| Title (largest) | `# Title` | the name of the output, for example "Lesson summary: Elasticity" | exactly one per reply |
| Header | `## Header` | the main parts of the reply | as needed |
| Sub-header | `### Sub-header` | the parts inside a header | as needed |
| Body | plain text | everything else | |

Do not use a fourth heading level. If a sub-header needs parts, use a bold lead-in at the start of a paragraph, for example **Step 1.**

Leave one blank line before and after every heading. Put a horizontal rule (`---`) between lessons, and nowhere else.

## 2. Paragraphs

1. One idea per paragraph. Two or three sentences, four at most.
2. A blank line between paragraphs. Never a wall of text.
3. Start with the point, then explain it. No warm-up sentences.
4. Bold a key term the first time it appears, and only then. No more than a few bold terms per section.
5. Plain words. Keep the lecturer's own terms and notation.

## 3. Lists and indentation

1. Use a bulleted list for items that are parallel, and a numbered list for steps in order.
2. One idea per bullet, one or two lines long.
3. Indent a sub-point under its parent bullet. Two levels at most.
4. Do not turn explanations into bullets. Reasoning goes in paragraphs.

Example:

```
- **Price ceiling:** a legal maximum price.
  - Binding only when set below the equilibrium price.
  - Creates a shortage.
```

## 4. Equations and maths

Write all maths in LaTeX so it is typeset. Never write formulas as plain keyboard text such as `x^2/(1-n)`.

1. **Inline maths** for a symbol or a short expression inside a sentence: `$P$`, `$Q_d = 20$`.
2. **Display maths** for every formula, and for anything with a fraction, root, sum, integral or more than one operator. Put it on its own line with a blank line above and below:

   ```
   $$E_d = \frac{\%\,\Delta Q_d}{\%\,\Delta P}$$
   ```

3. **Define every symbol** directly under the formula, as a short list, with units:

   ```
   where
   - $E_d$ = price elasticity of demand (no units)
   - $\Delta Q_d$ = change in quantity demanded
   ```

4. **Worked solutions** go one step per line, as numbered steps. Each step has a few words saying what is being done, then the maths on its own display line. Keep the equals signs aligned when a calculation runs over several lines:

   ```
   $$\begin{aligned}
   \text{slope} &= \frac{\Delta y}{\Delta x} \\
                &= \frac{6 - 3}{6 - 2} \\
                &= 0.75
   \end{aligned}$$
   ```

5. Carry units through every step and state them in the answer.
6. Finish every calculation with the result on its own line, in bold: **Answer:** $\text{slope} = 0.75$
7. Use proper symbols: `\times` for multiplication, `\frac{a}{b}` for fractions, `\Delta` for change, `\%` for percent, subscripts for labels (`$Q_d$`, not Qd).
8. Never put LaTeX inside a code block or a table cell where it would not render. If a table needs a formula, keep the formula short and inline.
9. Courses with no maths: this section does not apply. Do not force symbols into prose.

## 5. Tables

1. Use a table only to compare items across the same few features. Three columns at most, short cells.
2. Never put long sentences or steps in a table. Use sub-headers and lists instead.

## 6. Call-outs

Use block quotes for the three kinds of call-out, each starting with a bold label, one item per quote:

```
> **Important:** what the lecturer stressed, and why it matters.

> **Trap:** the mistake students make.
> **Avoid it:** what to do instead.

> **Don't forget:** the detail that is easy to leave out.
```

## 7. Questions and answers

```
**Q1.** (3 marks) The question text.

**Answer.** The answer, with working set out as in section 4.
```

Leave a blank line between the question and its answer, and between one question and the next.

## 8. Keep the page clean

1. Never print memory codes such as `L05.C3` or `[L05.F1]` in text the user reads. Say it in words: "Lesson 5, the slope formula". The only place codes may appear is the single **Flow** line at the very end.
2. Never show raw memory blocks, keys or `key: value` lines.
3. Name sources in words with a link, not as a bare URL in the middle of a sentence.
4. No decorative symbols, no emoji, no lines of capitals.
5. End with at most two short lines after the content: **Next** and **Flow**.
