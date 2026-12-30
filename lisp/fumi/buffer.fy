(export
  anchor
  anchored
  changed?
  checkpoint
  close
  column
  create
  find
  find-back
  length
  line
  line-count
  line-end
  line-of
  line-start
  next
  position
  previous
  redo
  release
  replace
  saved
  slice
  undo)

; remembers a position, which then moves along with the text around it. text
; written right there goes behind it, or in front with `after?: true`
(define (anchor buffer position after?: false)
  (buffer-anchor buffer position after?))

; where an anchor is now, or `nil` if it was released
(define (anchored buffer anchor)
  (buffer-anchored buffer anchor))

; whether a buffer has changed since it was saved
(define (changed? buffer)
  (buffer-changed buffer))

; ends a step, so that `undo` stops here
(define (checkpoint buffer)
  (buffer-checkpoint buffer))

; forgets a buffer and its text
(define (close buffer)
  (buffer-close buffer))

; how far a position is from the left, in columns
(define (column buffer position)
  (buffer-column buffer position))

; a new buffer that holds some text
(define (create text)
  (buffer-create text))

; where some text comes next, or `nil`
(define (find buffer text from)
  (buffer-find buffer text from))

; where some text came last before a position, or `nil`
(define (find-back buffer text from)
  (buffer-find-back buffer text from))

; how many characters there are
(define (length buffer)
  (buffer-length buffer))

; the text of a line, without its end
(define (line buffer number)
  (buffer-line buffer number))

; how many lines there are
(define (line-count buffer)
  (buffer-line-count buffer))

; where a line ends
(define (line-end buffer number)
  (buffer-line-end buffer number))

; the number of the line at a position
(define (line-of buffer position)
  (buffer-line-of buffer position))

; where a line starts
(define (line-start buffer number)
  (buffer-line-start buffer number))

; the position after the next character
(define (next buffer position)
  (buffer-next buffer position))

; the position in a line that is this many columns from the left
(define (position buffer line column)
  (buffer-position buffer line column))

; the position before the last character
(define (previous buffer position)
  (buffer-previous buffer position))

; does what was undone again and says where, or gives `nil`
(define (redo buffer)
  (buffer-redo buffer))

; forgets an anchor
(define (release buffer anchor)
  (buffer-release buffer anchor))

; puts text in place of what is there and says where it ends
(define (replace buffer start end text)
  (buffer-replace buffer start end text))

; remembers that the text was saved as it is
(define (saved buffer)
  (buffer-save buffer))

; the text between two positions
(define (slice buffer start end)
  (buffer-slice buffer start end))

; takes the last step back and says where, or gives `nil`
(define (undo buffer)
  (buffer-undo buffer))
