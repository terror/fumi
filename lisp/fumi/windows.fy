(import fumi/buffer)
(import fumi/editor only: [current open-documents say show-document])

(export beside
  close-window
  only-window
  other-window
  places
  split-below
  split-right)

; where a window was when you left it, as anchors that follow the text
(struct View buffer point mark top)

(struct Split beside? first second)

(struct Place document focused? x y width height)

(define focus 0)

(define newest 0)

(define layout focus)

(define views {})

(define (leave id)
  (define document (current))
  (define content document.buffer)
  (define (anchor position)
    (and position (buffer.anchor content position)))
  (set! views
    (put views id
      (View
        content
        (buffer.anchor content document.point
          after?: (= document.point (buffer.length content)))
        (anchor document.mark)
        (anchor (buffer.line-start content document.top))))))

(define (forget id)
  (define view (get views id))
  (for (anchor [view.point view.mark view.top])
    (when anchor
      (buffer.release view.buffer anchor)))
  (set! views (remove views id)))

; the document of a window that you left, or the current one if it was closed
(define (seen id)
  (define view (get views id))
  (define content view.buffer)
  (define document
    (find (open-documents) (fn (document) (= document.buffer content))))
  (if document
    (with document
      point: (buffer.anchored content view.point)
      mark: (and view.mark (buffer.anchored content view.mark))
      top: (buffer.line-of content (buffer.anchored content view.top))
      goal: nil)
    (current)))

(define (enter id)
  (define document (seen id))
  (forget id)
  (set! focus id)
  (show-document document))

(define (ids node)
  (if (Split? node) (append (ids node.first) (ids node.second)) [node]))

(define (after id)
  (define all (ids layout))
  (let loop (left all)
    (match left
      [found next & _] => (if (= found id) next (loop (rest left)))
      _ => (first all))))

(define (swap node id new)
  (cond
    (= node id) => new
    (Split? node) =>
      (with node
        first: (swap node.first id new)
        second: (swap node.second id new))
    else => node))

(define (without node id)
  (cond
    (not (Split? node)) => node
    (= node.first id) => node.second
    (= node.second id) => node.first
    else =>
      (with node
        first: (without node.first id)
        second: (without node.second id))))

(define (divide beside?)
  (set! newest (+ newest 1))
  (set! layout (swap layout focus (Split beside? focus newest)))
  (leave newest))

; shows the document in two windows, one above the other
(define (split-below)
  (divide false))

; shows the document in two windows, side by side
(define (split-right)
  (divide true))

; goes to the next window
(define (other-window)
  (define next (after focus))
  (unless (= next focus)
    (leave focus)
    (enter next)))

; does something in another window, which it opens if there is none
(define (beside action)
  (define old focus)
  (when (= (after old) old)
    (split-below))
  (other-window)
  (action)
  (leave focus)
  (enter old))

; closes the window you are in, but not its document
(define (close-window)
  (define old focus)
  (define next (after old))
  (if (= next old)
    (say "this is the only window")
    (begin
      (enter next)
      (set! layout (without layout old)))))

; closes every other window
(define (only-window)
  (for (id (keys views))
    (forget id))
  (set! layout focus))

(define (place node x y width height)
  (cond
    (not (Split? node)) =>
      [(Place
         (if (= node focus) (current) (seen node))
         (= node focus)
         x
         y
         width
         height)]
    node.beside? =>
      (let (left (div (- width 1) 2))
        (append
          (place node.first x y left height)
          (place node.second (+ x left 1) y (- width left 1) height)))
    else =>
      (let (above (div (+ height 1) 2))
        (append
          (place node.first x y width above)
          (place node.second x (+ y above) width (- height above))))))

; every window, with its document and its part of the screen
(define (places width height)
  (place layout 0 0 width height))
