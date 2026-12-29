(import fumi/buffer)
(import fumi/editor only: [current say update])
(import fumi/move only: [move-to word-end word-start])

(export
  cancel
  copy-region
  cut-line
  cut-region
  delete-backward
  delete-forward
  delete-word-backward
  delete-word-forward
  indent
  insert
  mark-all
  newline
  paste
  redo
  region
  set-mark
  undo)

(define clipboard "")

; the two ends of what is selected, or `nil`
(define (region)
  (define document (current))
  (when document.mark
    [(min document.mark document.point) (max document.mark document.point)]))

(define (change start end text)
  (define document (current))
  (define position (buffer.replace document.buffer start end text))
  (update mark: nil)
  (move-to position))

; writes text at the cursor, in place of what is selected
(define (insert text)
  (define document (current))
  (define [start end] (or (region) [document.point document.point]))
  (change start end text))

(define (delete-to position)
  (define document (current))
  (define [start end]
    (or
      (region)
      [(min position document.point) (max position document.point)]))
  (change start end ""))

(define (delete-backward)
  (define document (current))
  (delete-to (buffer.previous document.buffer document.point)))

(define (delete-forward)
  (define document (current))
  (delete-to (buffer.next document.buffer document.point)))

(define (delete-word-backward)
  (define document (current))
  (delete-to (word-start document.buffer document.point)))

(define (delete-word-forward)
  (define document (current))
  (delete-to (word-end document.buffer document.point)))

(define (indent)
  (insert "  "))

; starts a line with the same space in front as this one
(define (newline)
  (define document (current))
  (define text document.buffer)
  (define line (buffer.line-of text document.point))
  (define before
    (buffer.slice text (buffer.line-start text line) document.point))
  (define space
    (slice before 0
      (- (length before) (length (trim (string before "|"))) -1)))
  (insert (string "\n" space)))

(define (copy start end)
  (define document (current))
  (set! clipboard (buffer.slice document.buffer start end)))

(define (copy-region)
  (match (region)
    nil => (say "nothing is selected")
    [start end] =>
      (begin
        (copy start end)
        (update mark: nil))))

(define (cut-region)
  (match (region)
    nil => (say "nothing is selected")
    [start end] =>
      (begin
        (copy start end)
        (change start end ""))))

; cuts the rest of the line, or its end if nothing is left
(define (cut-line)
  (define document (current))
  (define text document.buffer)
  (define start document.point)
  (define end (buffer.line-end text (buffer.line-of text start)))
  (define stop (if (= start end) (buffer.next text start) end))
  (copy start stop)
  (change start stop ""))

(define (paste)
  (insert clipboard))

(define (set-mark)
  (define document (current))
  (update mark: document.point)
  (say "selecting"))

(define (mark-all)
  (define document (current))
  (move-to (buffer.length document.buffer))
  (update mark: 0))

(define (cancel)
  (update mark: nil))

(define (travel position)
  (if position
    (begin
      (update mark: nil)
      (move-to position))
    (say "nothing left")))

(define (redo)
  (define document (current))
  (travel (buffer.redo document.buffer)))

(define (undo)
  (define document (current))
  (travel (buffer.undo document.buffer)))
