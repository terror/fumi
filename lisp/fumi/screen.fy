(export cursor put width)

; shows the cursor at a place on the screen
(define (cursor x y)
  (place-cursor x y))

; draws text and says where it ends, with tabs counted from `origin:`
(define (put x y text style: "" origin: nil)
  (put-text x y (if (nil? origin) x origin) text style))

; how many columns some text takes
(define (width text)
  (text-width text))
