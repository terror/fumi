(import fumi/buffer)
(import fumi/edit)
(import fumi/editor
  only: [add-document
         current
         open-documents
         remove-document
         say
         show-document
         title
         update])
(import fumi/modes only: [mode-for])
(import fumi/move)
(import fumi/prompt only: [ask])
(import fumi/search only: [search search-back])
(import fumi/shell)
(import fumi/windows)
(import fy/files)
(import fy/path)

(export add-commands ask-command close open save save-as switch visit)

; shows a file, or starts one if there is nothing at the path
(define (open name)
  (define shown
    (find (open-documents) (fn (document) (= document.path name))))
  (cond
    shown => (show-document shown)
    (files.folder? name) => (error "`{name}` is a folder")
    else =>
      (add-document (if (files.exists? name) (files.read name) "")
        path: name)))

(define (matching-paths text)
  (define folder (or (path.folder text) ""))
  (if (and (not (empty? folder)) (not (files.folder? folder)))
    []
    (map (files.list (if (empty? folder) "." folder))
      (fn (name)
        (define found (path.join folder name))
        (if (files.folder? found) (string found "/") found)))))

(define (visit)
  (define document (current))
  (define folder (and document.path (path.folder document.path)))
  (ask "open: " open
    text: (if (or (nil? folder) (empty? folder)) "" (string folder "/"))
    complete: matching-paths))

(define (write-to name)
  (define document (current))
  (files.write name
    (buffer.slice document.buffer 0 (buffer.length document.buffer)))
  (buffer.saved document.buffer)
  (update path: name mode: (mode-for name))
  (say "saved `{name}`"))

(define (save-as)
  (ask "save as: "
    (fn (name)
      (if (empty? name) (say "nothing was saved") (write-to name)))
    complete: matching-paths))

(define (save)
  (define document (current))
  (if (nil? document.path) (save-as) (write-to document.path)))

; the title of a document, or its path if another one has the same title
(define (unique-name document)
  (define same
    (filter (open-documents)
      (fn (other) (= (title other) (title document)))))
  (if (= (length same) 1)
    (title document)
    (or document.path (title document))))

(define (switch)
  (define [_ & others] (open-documents))
  (define names (map others unique-name))
  (ask "switch to: "
    (fn (name)
      (define wanted (if (empty? name) (get names 0 "") name))
      (define found
        (find others (fn (document) (= (unique-name document) wanted))))
      (if found (show-document found) (say "`{name}` isn't open")))
    complete: (fn (_) names)))

(define (close)
  (define document (current))
  (if (buffer.changed? document.buffer)
    (ask "close without saving? (y/n) "
      (fn (answer)
        (when (= answer "y")
          (remove-document))))
    (remove-document)))

(define commands
  {"backward": move.backward
   "backward-word": move.backward-word
   "buffer-end": move.buffer-end
   "buffer-start": move.buffer-start
   "close": close
   "close-window": windows.close-window
   "copy-region": edit.copy-region
   "cut-line": edit.cut-line
   "cut-region": edit.cut-region
   "delete-backward": edit.delete-backward
   "delete-forward": edit.delete-forward
   "delete-word-backward": edit.delete-word-backward
   "delete-word-forward": edit.delete-word-forward
   "down": move.down
   "forward": move.forward
   "forward-word": move.forward-word
   "indent": edit.indent
   "line-end": move.line-end
   "line-start": move.line-start
   "mark-all": edit.mark-all
   "newline": edit.newline
   "only-window": windows.only-window
   "open": visit
   "other-window": windows.other-window
   "page-down": move.page-down
   "page-up": move.page-up
   "paste": edit.paste
   "pipe": shell.ask-pipe
   "redo": edit.redo
   "save": save
   "save-as": save-as
   "search": search
   "search-back": search-back
   "set-mark": edit.set-mark
   "shell": shell.ask-shell
   "split-below": windows.split-below
   "split-right": windows.split-right
   "stop": shell.stop
   "switch": switch
   "undo": edit.undo
   "up": move.up})

; makes functions available by name, as in `(add-commands {shout:})`
(define (add-commands more)
  (set! commands {& commands & more}))

(define (ask-command)
  (ask "command: "
    (fn (name)
      (match (get commands name nil)
        nil => (say "there is no command `{name}`")
        command => (command)))
    complete: (fn (_) (sort (keys commands)))))
