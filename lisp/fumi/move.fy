(import fumi/buffer)
(import fumi/editor only: [current update])
(import fy/regex)

(export
  backward
  backward-word
  buffer-end
  buffer-start
  down
  forward
  forward-word
  line-end
  line-start
  move-to
  page-down
  page-up
  up
  word-end
  word-start)

(define page 20)

; moves to a position
(define (move-to position)
  (define document (current))
  (update
    point: (max 0 (min position (buffer.length document.buffer)))
    goal: nil))

(define (backward)
  (define document (current))
  (move-to (buffer.previous document.buffer document.point)))

(define (forward)
  (define document (current))
  (move-to (buffer.next document.buffer document.point)))

(define (buffer-end)
  (define document (current))
  (move-to (buffer.length document.buffer)))

(define (buffer-start)
  (move-to 0))

(define (line-end)
  (define document (current))
  (define text document.buffer)
  (move-to (buffer.line-end text (buffer.line-of text document.point))))

(define (line-start)
  (define document (current))
  (define text document.buffer)
  (move-to (buffer.line-start text (buffer.line-of text document.point))))

(define (move-lines count)
  (define document (current))
  (define text document.buffer)
  (define goal (or document.goal (buffer.column text document.point)))
  (define line
    (max 0
      (min
        (+ (buffer.line-of text document.point) count)
        (- (buffer.line-count text) 1))))
  (update point: (buffer.position text line goal) goal:))

(define (down)
  (move-lines 1))

(define (page-down)
  (move-lines page))

(define (page-up)
  (move-lines (- page)))

(define (up)
  (move-lines -1))

; where the word after a position ends
(define (word-end text from)
  (let loop (from from line (buffer.line-of text from))
    (define end (buffer.line-end text line))
    (match (regex.positions (buffer.slice text from end) r"\w+")
      [[_ stop] & _] => (+ from stop)
      _ =>
        (if (= line (- (buffer.line-count text) 1))
          end
          (loop (buffer.line-start text (+ line 1)) (+ line 1))))))

; where the word before a position starts
(define (word-start text from)
  (let loop (from from line (buffer.line-of text from))
    (define start (buffer.line-start text line))
    (match (reverse (regex.positions (buffer.slice text start from) r"\w+"))
      [[found _] & _] => (+ start found)
      _ =>
        (if (= line 0)
          0
          (loop (buffer.line-end text (- line 1)) (- line 1))))))

(define (backward-word)
  (define document (current))
  (move-to (word-start document.buffer document.point)))

(define (forward-word)
  (define document (current))
  (move-to (word-end document.buffer document.point)))
