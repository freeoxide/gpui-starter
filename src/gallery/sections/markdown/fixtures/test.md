# Hello, **World**!

Inline image mix: larger PNG avatars <img src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAACAAAAAgCAIAAAD8GO2jAAAAKklEQVR42mNITvtIU8QwasGoBaMWjFowasGoBaMWjFowasGoBaMWDBULAMgi6FuioonrAAAAAElFTkSuQmCC" alt="Jason Lee avatar" width="32" height="32" /> and <img src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAACAAAAAgCAIAAAD8GO2jAAAAKklEQVR42mMQ2NlIU8QwasGoBaMWjFowasGoBaMWjFowasGoBaMWDBULAJz+KExTiyEPAAAAAElFTkSuQmCC" alt="GitHub avatar" width="32" height="32" /> stay inside the same text flow, and another SVG badge ![Rust](data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%2228%22%20height%3D%2228%22%3E%3Ccircle%20cx%3D%2214%22%20cy%3D%2214%22%20r%3D%2211%22%20fill%3D%22dimgray%22%2F%3E%3Ccircle%20cx%3D%2214%22%20cy%3D%2214%22%20r%3D%225%22%20fill%3D%22white%22%2F%3E%3C%2Fsvg%3E) should wrap with nearby text when the window is resized.

This is first paragraph, there have **BOLD**, _italic_, and ~~strikethrough~~, `code` text [^1] [^2].

This is an additional demonstration paragraph in English demonstrating more content for [Markdown GFM]. It includes various stylistic elements and plain text.

Link click handling: [open this link](https://github.com/longbridge/gpui-kit) to see the custom `TextView` callback open it in your browser.

![Img](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAeAAAAEOCAIAAADe+FMwAAADOElEQVR42u3UIRIBARiG4b2RLmiaIAn0HVXZJBr6Bs2MZCRRkjdLjiBJTuASf/jGPDPPCd7wNqPJAoBAjQQABg2AQQMYNAAGDWDQABg0AAYNYNAAGDSAQQNg0AAYNIBBA2DQAAYNgEEDGDQABg2AQQMYNACFgx7PWgACGTSAQQNg0AAGDYBBAxg0AAYNgEEDGDQABg1g0AAYNAAGDWDQABg0gEEDYNAABg2AQQNg0AAGDUDloKfLDoBABg1g0AAYNIBBA2DQAAYNgEEDYNAABg2AQQMYNAAGDYBBAxg0AAYNYNAAGDSAQQNg0AAYNIBBA1A56Pl6D0AggwYwaAAMGsCgATBoAIMGwKABMGgAgwbAoAEMGgCDBsCgAQwaAIMGMGgADBrAoAEwaAAMGsCgAagc9Ko7AhDIoAEMGgCDBjBoAAwawKABMGgADBrAoAEwaACDBsCgATBoAIMGwKABDBoAgwYwaAAMGgCDBjBoACoH3e4uAAQyaACDBsCgAQwaAIMGMGgADBoAgwYwaAAMGsCgATBoAAwawKABMGgAgwbAoAEMGgCDBsCgAQwagMpBb/o7AIEMGsCgATBoAIMGwKABDBoAgwbAoAEMGgCDBjBoAAwaAIMGMGgADBrAoAEwaACDBsCgATBoAIMGoHLQ2/MAQCCDBjBoAAwawKABMGgAgwbAoAEwaACDBsCgAQwaAIMGwKABDBoAgwYwaAAMGsCgATBoAAwawKABqBz04fYCIJBBAxg0AAYNYNAAGDSAQQNg0AAYNIBBA2DQAAYNgEEDYNAABg2AQQMYNAAGDWDQABg0AAYNYNAAVA66f7wBCGTQAAYNgEEDGDQABg1g0AAYNAAGDWDQABg0gEEDYNAAGDSAQQNg0AAGDYBBAxg0AAYNgEEDGDQAlYM+DR8AAhk0gEEDYNAABg2AQQMYNAAGDYBBAxg0AAYNYNAAGDQABg1g0AAYNIBBA2DQAAYNgEEDYNAABg1A5aCvzy8AgQwawKABMGgAgwbAoAEMGgCDBsCgAQwaAIMGMGgADBoAgwYwaAAMGsCgATBoAIMGwKABMGgAgwbAoAEMGgCDBsCgAQwaAIMG+DM/l82oUNHAiiEAAAAASUVORK5CYII=)

[Markdown GFM]: https://github.github.com/gfm/

[^1]: This is a footnote example.

[^2]: Here is another footnote.

## Basic formatting

### **Bold** text

You can mark some text as bold with **two asterisks**
or **two underscores**.

### **Italic** text

You can mark some text as italic with _asterisks_
or _underscores_.

### **_Bold and italic_**

Three stars gives **_bold and italic_**

### ~~Strikethrough~~

Using `~~two tildes~~` will strikethrough: ~~two tildes~~

## Blockquotes

> Blockquote: More complex nested inline style like **bold: _italic_**.
> This is second paragraph, it includes a block quote.

And this is next blockquote

> Hello, world!

### Nested blockquotes

> First level
>
> > Second level
> > Third level
>
> ```rs
> const FOO: &str = "bar";
> ```

## Code block

#### Rust

```rust
struct Repository {
    /// Name of the repository.
    name: String,
}

fn main() {
    let _ = Repository {
        name: "GPUI Component".to_string(),
    };

    println!("Hello, World!");
}
```

#### Python

```python
class Repository:
    """A repository."""

    def __init__(self, name: str):
        """Initialize the repository.

        Args:
            name: Name of the repository.
        """
        self.name = name
```

---

## Heading for [Links](https://www.google.com)

Here is a link to [Google](https://www.google.com), and another to [Rust](https://www.rust-lang.org).

## Image

![](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAeAAAAEOCAIAAADe+FMwAAADOElEQVR42u3UIRIBARiG4b2RLmiaIAn0HVXZJBr6Bs2MZCRRkjdLjiBJTuASf/jGPDPPCd7wNqPJAoBAjQQABg2AQQMYNAAGDWDQABg0AAYNYNAAGDSAQQNg0AAYNIBBA2DQAAYNgEEDGDQABg2AQQMYNACFgx7PWgACGTSAQQNg0AAGDYBBAxg0AAYNgEEDGDQABg1g0AAYNAAGDWDQABg0gEEDYNAABg2AQQNg0AAGDUDloKfLDoBABg1g0AAYNIBBA2DQAAYNgEEDYNAABg2AQQMYNAAGDYBBAxg0AAYNYNAAGDSAQQNg0AAYNIBBA1A56Pl6D0AggwYwaAAMGsCgATBoAIMGwKABMGgAgwbAoAEMGgCDBsCgAQwaAIMGMGgADBrAoAEwaAAMGsCgAagc9Ko7AhDIoAEMGgCDBjBoAAwawKABMGgADBrAoAEwaACDBsCgATBoAIMGwKABDBoAgwYwaAAMGgCDBjBoACoH3e4uAAQyaACDBsCgAQwaAIMGMGgADBoAgwYwaAAMGsCgATBoAAwawKABMGgAgwbAoAEMGgCDBsCgAQwagMpBb/o7AIEMGsCgATBoAIMGwKABDBoAgwbAoAEMGgCDBjBoAAwaAIMGMGgADBrAoAEwaACDBsCgATBoAIMGoHLQ2/MAQCCDBjBoAAwawKABMGgAgwbAoAEwaACDBsCgAQwaAIMGwKABDBoAgwYwaAAMGsCgATBoAAwawKABqBz04fYCIJBBAxg0AAYNYNAAGDSAQQNg0AAYNIBBA2DQAAYNgEEDYNAABg2AQQMYNAAGDWDQABg0AAYNYNAAVA66f7wBCGTQAAYNgEEDGDQABg1g0AAYNAAGDWDQABg0gEEDYNAAGDSAQQNg0AAGDYBBAxg0AAYNgEEDGDQAlYM+DR8AAhk0gEEDYNAABg2AQQMYNAAGDYBBAxg0AAYNYNAAGDQABg1g0AAYNIBBA2DQAAYNgEEDYNAABg1A5aCvzy8AgQwawKABMGgAgwbAoAEMGgCDBsCgAQwaAIMGMGgADBoAgwYwaAAMGsCgATBoAIMGwKABMGgAgwbAoAEMGgCDBsCgAQwaAIMG+DM/l82oUNHAiiEAAAAASUVORK5CYII=)

### SVG

![Rust](data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%2228%22%20height%3D%2228%22%3E%3Ccircle%20cx%3D%2214%22%20cy%3D%2214%22%20r%3D%2211%22%20fill%3D%22dimgray%22%2F%3E%3Ccircle%20cx%3D%2214%22%20cy%3D%2214%22%20r%3D%225%22%20fill%3D%22white%22%2F%3E%3C%2Fsvg%3E)

## Table

| Header 1 | Centered | Header 3                             | Align Right |
| -------- | :------: | ------------------------------------ | ----------: |
| Cell 0   |  Cell 1  | This is a long cell with line break. |      Cell 3 |
| Row 2    |  Row 2   | Row 2<br>[Link](https://github.com)  |       Row 2 |
| Row 3    | **Bold** | Row 3                                |       Row 3 |

See the way the text is aligned, depending on the position of `':'`

| Syntax    | Description |   Test Text |
| :-------- | :---------: | ----------: |
| Header    |    Title    | Here's this |
| Paragraph |    Text     |    And more |

## Lists

### Bulleted List

- Bullet 1, this is **very long** and needs to be wrapped to the next line, display should be wrapped to the next line as well.
  Continuation paragraph that should appear below.
- Bullet 2, the `second` bullet item is also long and needs to be wrapped to the next line.
  - Bullet 2.1
    This is a `deepth continuation` paragraph.
    - Bullet 2.1.1
      - Bullet 2.1.1.1
    - Bullet 2.1.2

  - Bullet 2.2

- Bullet 3

### Numbered List

1. Numbered item 1
   1. Numbered item 1.1
      1. Numbered item 1.1.1
   1. Numbered item 1.2
2. Numbered item 2
3. Numbered item 3

### To-Do List

- [x] Task 1, a long long text task, this line is very long and needs to be wrapped to the next line, display should be wrapped to the next line as well.
- [ ] Task 2, going to do something if there is a long text that needs to be wrapped to the next line.
- [ ] Task 3

### Block content in list items

1. A fenced code block:

   ```rust
   fn main() {
       println!("Nested code block");
   }
   ```

2. A blockquote:

   > Blockquotes inside list items should remain visible.

3. A table:

   | Name  | Value |
   | ----- | ----- |
   | Alpha | 1     |
   | Beta  | 2     |

4. A heading:

   #### Heading inside a list item

## Heading

Add `##` at the beginning of a line to set as Heading.
You can use up to 6 `#` symbols for the corresponding Heading levels

## Heading 2

This is paragraph of the heading 2.

### Heading 3

This is paragraph of the heading 3.

#### Heading 4

This is paragraph of the heading 4.

##### Heading 5

This is paragraph of the heading 5.

###### Heading 6

This is paragraph of the heading 6.

## HTML

### Paragraph and Text

<div>
    Here is a test in div.
    <p>This is a paragraph inside a div element, have <a href="https://google.com">link</a>, <strong>bold</strong>, <em>italic</em>, and <code>code</code> text.</p>
    <div>
        <p>This is second paragraph.</p>
    </div>
    A text after div.
</div>

### List

<ol>
<li>Numbered item 1</li>
<li>Numbered item 2</li>
</ol>

<ul>
<li>Bullet 1</li>
<li>Bullet 2</li>
</ul>

### Table

<table>
<thead>
<tr>
<td>Head 1</td>
<td>Head 2</td>
</tr>
</thead>
<tbody>
<tr>
<td><strong>Cell</strong> 1</td>
<td>Cell 2</td>
</tr>
<tr>
<td>Cell 3</td>
<td>Cell 4</td>
</tr>
</tbody>
</table>

### Image

<img src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAeAAAAEOCAIAAADe+FMwAAADOElEQVR42u3UIRIBARiG4b2RLmiaIAn0HVXZJBr6Bs2MZCRRkjdLjiBJTuASf/jGPDPPCd7wNqPJAoBAjQQABg2AQQMYNAAGDWDQABg0AAYNYNAAGDSAQQNg0AAYNIBBA2DQAAYNgEEDGDQABg2AQQMYNACFgx7PWgACGTSAQQNg0AAGDYBBAxg0AAYNgEEDGDQABg1g0AAYNAAGDWDQABg0gEEDYNAABg2AQQNg0AAGDUDloKfLDoBABg1g0AAYNIBBA2DQAAYNgEEDYNAABg2AQQMYNAAGDYBBAxg0AAYNYNAAGDSAQQNg0AAYNIBBA1A56Pl6D0AggwYwaAAMGsCgATBoAIMGwKABMGgAgwbAoAEMGgCDBsCgAQwaAIMGMGgADBrAoAEwaAAMGsCgAagc9Ko7AhDIoAEMGgCDBjBoAAwawKABMGgADBrAoAEwaACDBsCgATBoAIMGwKABDBoAgwYwaAAMGgCDBjBoACoH3e4uAAQyaACDBsCgAQwaAIMGMGgADBoAgwYwaAAMGsCgATBoAAwawKABMGgAgwbAoAEMGgCDBsCgAQwagMpBb/o7AIEMGsCgATBoAIMGwKABDBoAgwbAoAEMGgCDBjBoAAwaAIMGMGgADBrAoAEwaACDBsCgATBoAIMGoHLQ2/MAQCCDBjBoAAwawKABMGgAgwbAoAEwaACDBsCgAQwaAIMGwKABDBoAgwYwaAAMGsCgATBoAAwawKABqBz04fYCIJBBAxg0AAYNYNAAGDSAQQNg0AAYNIBBA2DQAAYNgEEDYNAABg2AQQMYNAAGDWDQABg0AAYNYNAAVA66f7wBCGTQAAYNgEEDGDQABg1g0AAYNAAGDWDQABg0gEEDYNAAGDSAQQNg0AAGDYBBAxg0AAYNgEEDGDQAlYM+DR8AAhk0gEEDYNAABg2AQQMYNAAGDYBBAxg0AAYNYNAAGDQABg1g0AAYNIBBA2DQAAYNgEEDYNAABg1A5aCvzy8AgQwawKABMGgAgwbAoAEMGgCDBsCgAQwaAIMGMGgADBoAgwYwaAAMGsCgATBoAIMGwKABMGgAgwbAoAEMGgCDBsCgAQwaAIMG+DM/l82oUNHAiiEAAAAASUVORK5CYII=" alt="The Best Programming Languages to Learn in 2025" width="100%" />

## HTML additions in 0.13

Inline semantics: press <kbd>Ctrl</kbd> + <kbd>K</kbd> to open the palette, set <var>x</var> to the <ins>inserted</ins> value, and read the result from <samp>stdout</samp>.

Subscripts and superscripts: H<sub>2</sub>O is water, and E = mc<sup>2</sup> relates mass and energy.

<dl><dt>Term</dt><dd>Definition</dd></dl>

<div align="center">This block is centered by its align attribute.</div>

A broken image keeps its alt text as a placeholder:

![Missing image](https://example.invalid/missing.png)

## Unsupported

### HTML

<details>
<summary>Click to expand</summary>
<div>
    <p>This is a paragraph <a href="https://google.com">inside</a> a details element.</p>
    <p>This is second paragraph.</p>
</div>
</details>

### Math

Inline math renders in the same text flow, for example $e^{i\pi} + 1 = 0$ and $a^2 + b^2 = c^2$.

$$
\frac{\alpha + \beta}{\sqrt{\gamma}} = \sum_{i=1}^{n} i^2
$$

## Markers

It also catches markers inside inline `code` and fenced blocks:

```rust
fn render() {
    // TODO: cache the parsed AST between frames
    // FIXME: handle empty input without a panic
}
```

This is final paragraph, it includes a code block and a list of items.

### Custom components

A custom Markdown parser converts project-specific syntax into typed nodes,
then registered renderers turn those nodes into arbitrary interactive
components.

Ticker blocks render as compact one-line quote rows:

$AAPL.US

$TSLA.US

A `<UserCard />` block renders a user card with a 24px avatar and a follow
button:

<UserCard id="huacnlee" />

<UserCard id="madcodelife" />

### Mentions

Ask [@huacnlee](mention:huacnlee) or [@madcodelife](mention:madcodelife) for a review. Hover over a mention to see the profile card.

## Task markers

These marker words stay plain text in the source editor; the semantic
tokens provider that would color them needs a crate this app does not
depend on:

- TODO: support nested task lists
- FIXME: links with parentheses break parsing
- XXX: revisit the table column-width heuristic
- HACK: temporary workaround for footnote ordering
- NOTE: math blocks require the `$$` fence
