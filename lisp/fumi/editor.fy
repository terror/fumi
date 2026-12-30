(import fumi/buffer)
(import fumi/modes only: [mode-for])
(import fy/path)

(export
  Document
  add-document
  current
  message
  open-documents
  remove-document
  say
  show-document
  title
  update)

(struct Document
  buffer
  path: nil
  name: nil
  mode: nil
  point: 0
  mark: nil
  top: 0
  goal: nil)

(define documents [])

(define note "")

; makes a document from some text and shows it
(define (add-document text path: nil name: nil)
  (define document
    (Document (buffer.create text) path: name: mode: (mode-for path)))
  (set! documents [document & documents]))

; the document you are looking at
(define (current)
  (first documents))

; what the last line says
(define (message)
  note)

; every open document, with the last one you looked at first
(define (open-documents)
  documents)

; closes the document you are looking at
(define (remove-document)
  (define document (current))
  (set! documents (rest documents))
  (buffer.close document.buffer)
  (when (empty? documents)
    (add-document "")))

(define (replace-current document)
  (set! documents [document & (rest documents)]))

; shows some text on the last line
(define (say text)
  (set! note text))

; makes a document that is open the current one
(define (show-document document)
  (set! documents
    [document
     & (filter documents
         (fn (other) (not (= other.buffer document.buffer))))]))

; the short name of a document
(define (title document)
  (cond
    document.path => (path.name document.path)
    document.name => document.name
    else => "scratch"))

; changes what is known about the current document
(macro (update change ...)
  (replace-current (with (current) change ...)))
