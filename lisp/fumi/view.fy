(import fumi/buffer)
(import fumi/edit only: [region])
(import fumi/editor only: [current message title update])
(import fumi/prompt only: [active? prompt-text])
(import fumi/screen)
(import fumi/theme only: [style])
(import fy/regex)
(import fy/text)

(export show)

(define (scroll top line rows)
  (max 0 (min line (max top (+ (- line rows) 1)))))

; where the rules of a mode apply in a line, without overlaps
(define (spans rules line)
  (define found
    (sort-by
      (append
        & (map rules
            (fn ([pattern name])
              (map (regex.positions line pattern)
                (fn ([start end]) [start end name])))))
      first))
  (define [kept _]
    (fold found [[] 0]
      (fn ([kept free] [start end name])
        (if (>= start free)
          [[[start end name] & kept] end]
          [kept free]))))
  kept)

(define (put-part line start end y origin name)
  (screen.put
    (+ origin (screen.width (slice line 0 start)))
    y
    (slice line start end)
    style: (style name)
    origin:))

(define (put-line line y origin rules)
  (screen.put origin y line style: (style "text"))
  (for ([start end name] (spans rules line))
    (put-part line start end y origin name)))

(define (put-region line from y origin selected)
  (match selected
    [start end] =>
      (let (start (max 0 (- start from)) end (min (length line) (- end from)))
        (when (< start end)
          (put-part line start end y origin "region")))
    _ => nil))

(define (put-status document line column width y)
  (define mark (if (buffer.changed? document.buffer) "+" " "))
  (define left " {(title document)} {mark}")
  (define right "{document.mode.name}  {(+ line 1)}:{(+ column 1)} ")
  (screen.put 0 y (text.repeat " " width) style: (style "status"))
  (screen.put 0 y left style: (style "status"))
  (screen.put (- width (screen.width right)) y right style: (style "status")))

(define (put-message y)
  (if (active?)
    (let ([label typed hint] (prompt-text))
      (define start (screen.put 0 y label style: (style "prompt")))
      (define end (screen.put start y typed))
      (screen.put (+ end 2) y hint style: (style "comment"))
      (screen.cursor end y))
    (screen.put 0 y (message) style: (style "message"))))

; draws everything
(define (show width height)
  (define rows (- height 2))
  (define document (current))
  (define content document.buffer)
  (define line (buffer.line-of content document.point))
  (define column (buffer.column content document.point))
  (define top (scroll document.top line rows))
  (define count (buffer.line-count content))
  (define gutter (+ (length (string count)) 2))
  (define left (max 0 (+ (- column (- width gutter)) 1)))
  (define selected (region))
  (update top:)
  (for (y (range 0 (max 0 (min rows (- count top)))))
    (define number (+ top y))
    (define text-here (buffer.line content number))
    (define origin (- gutter left))
    (put-line text-here y origin document.mode.rules)
    (put-region text-here
      (buffer.line-start content number)
      y
      origin
      selected)
    (screen.put 0 y
      (string (text.pad-left (string (+ number 1)) (- gutter 1)) " ")
      style: (style "line-number")))
  (screen.cursor (+ gutter (- column left)) (- line top))
  (put-status document line column width rows)
  (put-message (+ rows 1)))
