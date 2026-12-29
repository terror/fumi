(import fumi/buffer)
(import fumi/modes only: [mode-for])
(import fy/path)

(export
  Document
  add-document
  current
  find-document
  message
  open-documents
  remove-document
  say
  title
  update)

(struct Document buffer path: nil mode: nil point: 0 mark: nil top: 0 goal: nil)

(define documents [])

(define note "")

; makes a document from some text and shows it
(define (add-document text path: nil)
  (define document
    (Document (buffer.create text) path: mode: (mode-for path)))
  (set! documents [document & documents]))

; the document you are looking at
(define (current)
  (first documents))

; shows the open document with this path or name, or gives `nil`
(define (find-document name)
  (define found
    (find documents
      (fn (document) (or (= document.path name) (= (title document) name)))))
  (when found
    (set! documents
      [found
       & (filter documents
           (fn (document) (not (= document.buffer found.buffer))))])
    found))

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

; the short name of a document
(define (title document)
  (if (nil? document.path) "scratch" (path.name document.path)))

; changes what is known about the current document
(macro (update change ...)
  (replace-current (with (current) change ...)))
