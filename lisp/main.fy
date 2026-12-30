(import fumi/buffer)
#;(allow unused-import)
(import fumi/commands
  only: [add-commands ask-command close open save save-as switch visit])
(import fumi/edit)
#;(allow unused-import)
(import fumi/editor
  only: [add-document
         current
         message
         open-documents
         remove-document
         say
         title
         update])
#;(allow unused-import)
(import fumi/keys only: [bind lookup with-key])
#;(allow unused-import)
(import fumi/modes only: [Mode add-mode])
(import fumi/move)
(import fumi/prompt only: [active? ask press])
(import fumi/search only: [search search-back])
(import fumi/shell)
#;(allow unused-import)
(import fumi/theme only: [set-style style])
(import fumi/view)
(import fumi/windows)

(define pending [])

(define typing false)

(define (leave)
  (shell.stop-all)
  (quit-now))

(define (quit)
  (define changed
    (filter (open-documents)
      (fn (document) (buffer.changed? document.buffer))))
  (if (empty? changed)
    (leave)
    (ask "quit without saving {(join (map changed title) ", ")}? (y/n) "
      (fn (answer)
        (when (= answer "y")
          (leave))))))

; asks for some code and shows its value
(define (ask-code)
  (ask "run: "
    (fn (source)
      (say (string (evaluate source))))))

(define (step)
  (define document (current))
  (buffer.checkpoint document.buffer)
  (set! typing false))

(define (type text)
  (unless (and typing (not (= text " ")))
    (step))
  (edit.insert text)
  (set! typing true))

(define (on-key key text)
  (say "")
  (if (active?) (press key text) (run-keys [& pending key] text)))

(define (run-keys keys text)
  (define document (current))
  (define found (lookup document.mode.keys keys))
  (define names (join keys " "))
  (set! pending [])
  (cond
    (map? found) =>
      (begin
        (set! pending keys)
        (say names))
    found =>
      (begin
        (step)
        (found))
    (and text (= (length keys) 1)) => (type text)
    else => (say "`{names}` does nothing")))

(define (on-paste text)
  (step)
  (edit.insert (replace (replace text "\r\n" "\n") "\r" "\n")))

; whether to call `on-tick` again soon
(define (waiting?)
  (shell.busy?))

(define (on-tick)
  (shell.tick))

(define (draw width height)
  (view.show width height))

(define (report text)
  (say text))

(add-commands {quit: run: ask-code})

(for ([keys command]
       [["alt-!" shell.ask-shell]
        ["alt-:" ask-code]
        ["alt-<" move.buffer-start]
        ["alt->" move.buffer-end]
        ["alt-b" move.backward-word]
        ["alt-backspace" edit.delete-word-backward]
        ["alt-d" edit.delete-word-forward]
        ["alt-f" move.forward-word]
        ["alt-v" move.page-up]
        ["alt-w" edit.copy-region]
        ["alt-x" ask-command]
        ["alt-|" shell.ask-pipe]
        ["backspace" edit.delete-backward]
        ["ctrl-/" edit.undo]
        ["ctrl-_" edit.undo]
        ["ctrl-a" move.line-start]
        ["ctrl-b" move.backward]
        ["ctrl-c" shell.stop]
        ["ctrl-d" edit.delete-forward]
        ["ctrl-e" move.line-end]
        ["ctrl-f" move.forward]
        ["ctrl-g" edit.cancel]
        ["ctrl-k" edit.cut-line]
        ["ctrl-n" move.down]
        ["ctrl-p" move.up]
        ["ctrl-r" search-back]
        ["ctrl-s" search]
        ["ctrl-space" edit.set-mark]
        ["ctrl-v" move.page-down]
        ["ctrl-w" edit.cut-region]
        ["ctrl-x 0" windows.close-window]
        ["ctrl-x 1" windows.only-window]
        ["ctrl-x 2" windows.split-below]
        ["ctrl-x 3" windows.split-right]
        ["ctrl-x b" switch]
        ["ctrl-x ctrl-c" quit]
        ["ctrl-x ctrl-f" visit]
        ["ctrl-x ctrl-s" save]
        ["ctrl-x ctrl-w" save-as]
        ["ctrl-x h" edit.mark-all]
        ["ctrl-x k" close]
        ["ctrl-x o" windows.other-window]
        ["ctrl-x u" edit.undo]
        ["ctrl-y" edit.paste]
        ["alt-/" edit.redo]
        ["delete" edit.delete-forward]
        ["down" move.down]
        ["end" move.line-end]
        ["enter" edit.newline]
        ["escape" edit.cancel]
        ["home" move.line-start]
        ["left" move.backward]
        ["page-down" move.page-down]
        ["page-up" move.page-up]
        ["right" move.forward]
        ["tab" edit.indent]
        ["up" move.up]])
  (bind keys command))

(add-document "")
