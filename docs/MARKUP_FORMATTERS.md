# HTML and CSS formatters

Four native source tools are being integrated into **Utilities → Code & web**:
HTML Formatter, HTML Minifier, CSS Formatter and CSS Minifier. Each starts with
its named language and operation; all four let you switch between HTML/CSS and
Beautify/Minify. This guide describes the current source implementation and
contract. Focused signed-app runtime and all 24 native file/clipboard checks passed; release packaging remains pending;
see the [validation record](testing/markup-formatters-validation.json).

## Format source

Paste into **HTML source** or **CSS source**, or choose **Open** to import UTF-8.
Select the language and operation, then **Format HTML**, **Format CSS**,
**Minify HTML** or **Minify CSS**. Source and result appear alongside each other
in wide windows and stack in narrow windows. Separate language drafts retain
your work. Source is processed locally, never executed or rendered as a page.

Beautify offers **2 spaces**, **4 spaces** or **Tab** indentation. **Comments**
defaults to **Preserve**. **Remove ordinary** retains license comments and
separators needed to keep CSS tokens distinct; protected custom-property values
can retain comments too. HTML conditional comments remain preserved.

## Copy and save

**Copy result** copies the complete result; **Save result** writes those same
UTF-8 bytes using the system picker. Byte counts describe UTF-8 sizes, not
character counts. Minification savings can be small when whitespace must remain.
There is no additional export newline. Empty source produces a valid empty file.
Large results show a selectable 16 KiB preview; Copy and Save retain all bytes.

Changing source or options makes the previous result stale and disables its
export until you run again. Failed parsing must not expose a partial result.
Cancelling Open or Save preserves the draft; replacing existing source and
**Clear source** use confirmation controls.

## Preservation and limits

The formatter preserves attribute values, mixed text, script and other raw-text
content, template/foreign content, and CSS custom-property value bytes. Unknown
CSS at-rules remain unchanged, including EOF-only preludes without an added newline. HTML minification also processes CSS inside
HTML `<style>` blocks with absent, empty or `text/css` type; other embedded
languages remain untouched. JavaScript and inline style attributes are not minified.

Leading BOMs and protected original line endings remain. Newly inserted layout
uses LF. CSS Beautify normally ends generated layout with LF; opaque unknown
at-rules retain their original ending. HTML retains trailing text exactly and
adds LF only after final structural markup.

Input is limited to **256 KiB** and output to **1 MiB**, with additional nesting,
token and attribute limits. Malformed or over-budget input reports an error.
SCSS/Less selector interpolation rejects, including inside selector functions;
this is not a Sass/Less compiler. The 128-level HTML source-nesting limit is
checked before forwarding each tag to the parser; it does not measure repaired
DOM ancestry. Formatting is not validation or sanitization: unknown properties can remain,
and added layout whitespace can affect CSS or scripts that inspect text nodes.
Preservation does not guarantee identical rendering under arbitrary styles.
The [behavior contract](testing/markup-formatters-contract.md) records these
boundaries and the independent test cases.
