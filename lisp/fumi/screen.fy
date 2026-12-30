(export clip cursor put width)

; draws only inside this part of the screen from now on, and counts from its
; corner
(define (clip x y width height)
  (clip-screen x y width height))

; shows the cursor at a place on the screen
(define (cursor x y)
  (place-cursor x y))

; draws text and says where it ends, with tabs counted from `origin:`
(define (put x y text style: "" origin: nil)
  (put-text x y (if (nil? origin) x origin) text style))

; how many columns some text takes
(define (width text)
  (text-width text))
