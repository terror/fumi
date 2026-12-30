(export set-style style)

(define styles
  {comment: "bright-black"
   constant: "cyan"
   divider: "bright-black"
   function: "blue"
   heading: "bold blue"
   keyword: "magenta"
   line-number: "bright-black"
   message: ""
   prompt: "bold"
   region: "reverse"
   status: "reverse"
   status-other: "reverse bright-black"
   string: "green"
   text: ""
   type: "yellow"})

; changes how something looks, such as `"bold red on #202020"`
(define (set-style name text)
  (set! styles (put styles name text)))

; how something looks
(define (style name)
  (get styles name ""))
