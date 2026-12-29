(import fumi/buffer)
(import fumi/editor only: [current say update])
(import fumi/move only: [move-to])
(import fumi/prompt only: [ask prompt-text])

(export search search-back)

(define last "")

(define (show found text)
  (if (nil? found)
    (say "`{text}` isn't there")
    (begin
      (move-to (+ found (length text)))
      (update mark: found))))

(define (after text from)
  (define document (current))
  (or
    (buffer.find document.buffer text from)
    (buffer.find document.buffer text 0)))

(define (before text from)
  (define document (current))
  (or
    (buffer.find-back document.buffer text from)
    (buffer.find-back document.buffer text (buffer.length document.buffer))))

(define (start-search label step)
  (define start (current))
  (define (change text)
    (if (empty? text)
      (update point: start.point mark: start.mark)
      (show (step text start.point) text)))
  (define (again find)
    (define [_ typed _] (prompt-text))
    (define document (current))
    (define text (if (empty? typed) last typed))
    (unless (empty? text)
      (show (find text (or document.mark document.point)) text)))
  (ask label
    (fn (text)
      (update mark: nil)
      (unless (empty? text)
        (set! last text)))
    cancel: (fn () (update point: start.point mark: start.mark))
    change:
    keys: {"ctrl-r": (fn () (again before))
           "ctrl-s": (fn ()
                       (again (fn (text from) (after text (+ from 1)))))}))

(define (search)
  (start-search "search: " after))

(define (search-back)
  (start-search "search back: " before))
