(export active? ask press prompt-text write)

(struct Prompt
  label
  accept
  text: ""
  cancel: nil
  change: nil
  complete: nil
  keys: {}
  hint: "")

(define prompt nil)

(define (active?)
  (not (nil? prompt)))

; asks for a line of text and calls `accept` with it
(define (ask label
          accept
          text: ""
          cancel: nil
          change: nil
          complete: nil
          keys: {})
  (set! prompt
    (Prompt label accept text: cancel: change: complete: keys:)))

; the parts of the last line while something is asked
(define (prompt-text)
  [prompt.label prompt.text prompt.hint])

; replaces what was typed
(define (write text)
  (set! prompt (with prompt text: hint: ""))
  (when prompt.change
    (prompt.change text)))

(define (shared a b)
  (let loop (end (min (length a) (length b)))
    (define start (slice a 0 end))
    (if (starts-with? b start) start (loop (- end 1)))))

(define (complete)
  (when prompt.complete
    (define found
      (filter (prompt.complete prompt.text)
        (fn (name) (starts-with? name prompt.text))))
    (unless (empty? found)
      (write (fold found (first found) shared)))
    (set! prompt
      (with prompt
        hint: (match found
                [] => "no match"
                [_] => ""
                _ => (join (take found 8) "  "))))))

; handles a key while something is asked
(define (press key text)
  (define {accept: cancel: keys:} (fields))
  (define typed prompt.text)
  (cond
    (contains? keys key) => ((get keys key))
    (= key "enter") =>
      (begin
        (set! prompt nil)
        (accept typed))
    (contains? ["ctrl-g" "escape"] key) =>
      (begin
        (set! prompt nil)
        (when cancel
          (cancel)))
    (= key "backspace") =>
      (write (slice typed 0 (max 0 (- (length typed) 1))))
    (= key "ctrl-u") => (write "")
    (= key "tab") => (complete)
    text => (write (string typed text))
    else => nil))

(define (fields)
  {accept: prompt.accept cancel: prompt.cancel keys: prompt.keys})
