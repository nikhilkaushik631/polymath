# Polymath Tool Review

## Purpose and atmosphere
A local selection board for the owner reviewing a long catalogue on a Mac in daylight. Familiar, compact product controls support repeated Keep/Reject decisions. The catalogue is a planning inventory, not a claim that every tool ships today.

## Visual system
Preserve Polymath's neutral surfaces and restrained accents. Light canvas #f6f7f8, white cards, ink #20272b, muted text #59636a, and green #17624f for selections. The charcoal #202a30 masthead anchors the product identity. Red #a23b40 communicates rejection only. Dark mode maps these semantic roles separately. No promotional imagery or fabricated metrics.

Use the platform sans family for readable product labels. Titles 2.3rem, section titles 1.25rem, tool names 1.07rem; body and controls remain compact. Names wrap without truncation. Sidebar counts and totals use tabular numbers.

## Layout and behavior
A 238px category rail, one working area, a persistent catalogue search and distinct cards with direct Keep/Reject/Reset controls. Equal cards are intentional units of selection, as requested. Two columns on desktop, one below 800px, three only on very wide screens. Mobile categories scroll horizontally without expanding the page.

Native buttons, selects, progress and dialog provide keyboard behavior. Focus has a visible 3px ring; decision labels and pressed states supplement color. Bulk actions require a count-specific confirmation and support undo. Every tool name remains searchable and visible. Export and import make locally stored choices portable.

## Motion and constraints
150ms color/border feedback, no idle motion. Respect reduced motion. No gradients, decorative shadows, nested cards, remote fonts, installation steps or framework builds. Use semantic HTML and CSS; shadcn's composition guidance informs hierarchy, but no shadcn components are installed. Marketing/Google Stitch generation rules do not apply to this task interface.
