(import fumi/buffer)
(import fumi/edit)
(import fumi/editor
  only: [add-document current open-documents say show-document update])
(import fumi/prompt only: [ask])
(import fumi/windows)
(import fy/path)
(import fy/process)

(export ask-pipe ask-shell busy? shell stop stop-all tick)

; a command that is going, and the buffer its output goes to
(struct Job task content line)

(define jobs [])

(define (arguments line)
  (if (process.variable "ComSpec") ["cmd" "/C" line] ["sh" "-c" line]))

(define (current-folder)
  (define document (current))
  (match (and document.path (path.folder document.path))
    (or nil "") => nil
    folder => folder))

; adds text to the end, and stays there if you were there
(define (write content text)
  (define document (current))
  (define end (buffer.length content))
  (define follow?
    (and (= document.buffer content) (= document.point end)))
  (buffer.replace content end end (replace text "\r" ""))
  (buffer.saved content)
  (when follow?
    (update point: (buffer.length content))))

(define (finish job)
  (define end (buffer.length job.content))
  (define status (process.status job.task))
  (define result (if (nil? status) "stopped" "ended with {status}"))
  (unless (= (buffer.slice job.content (max 0 (- end 1)) end) "\n")
    (write job.content "\n"))
  (write job.content "[{result}]\n")
  (say "`{job.line}` {result}"))

; shows what a command wrote, and gives whether it is still going
(define (advance job)
  (cond
    (not
      (any? (open-documents)
        (fn (document) (= document.buffer job.content)))) =>
      (begin
        (process.stop job.task)
        false)
    (process.running? job.task) =>
      (begin
        (write job.content (process.read job.task))
        true)
    else =>
      (begin
        (finish job)
        false)))

(define (try-advance job)
  (try (advance job)
    (catch
      (Error message) =>
        (begin
          (process.stop job.task)
          (say "`{job.line}`: {message}")
          false))))

; whether any command is going
(define (busy?)
  (not (empty? jobs)))

; follows the commands that are going
(define (tick)
  (set! jobs (filter jobs try-advance)))

(define (show-output name)
  (define shown
    (find (open-documents) (fn (document) (= document.name name))))
  (if shown (show-document shown) (add-document "" name:))
  (define document (current))
  (define content document.buffer)
  (buffer.replace content 0 (buffer.length content) "")
  (update point: 0 mark: nil top: 0)
  content)

; runs a command and shows its output in another window
(define (shell line)
  (define name "*{line}*")
  (if (any? jobs (fn (job) (= job.line line)))
    (say "`{line}` is still going")
    (begin
      (define task (process.start & (arguments line) folder: (current-folder)))
      (windows.beside
        (fn ()
          (define content (show-output name))
          (write content "$ {line}\n")
          (set! jobs [(Job task content line) & jobs]))))))

(define (ask-shell)
  (ask "shell: "
    (fn (line)
      (unless (empty? line)
        (shell line)))))

(define (pipe line)
  (unless (edit.region)
    (edit.mark-all))
  (define document (current))
  (define [start end] (edit.region))
  (define {status: output: error:}
    (process.run & (arguments line)
      input: (buffer.slice document.buffer start end)
      folder: (current-folder)))
  (if (= status 0)
    (edit.insert (replace output "\r" ""))
    (say "`{line}` failed: {(trim error)}")))

; puts what is selected, or everything, through a command
(define (ask-pipe)
  (ask "pipe through: "
    (fn (line)
      (unless (empty? line)
        (pipe line)))))

; stops the command whose output you are looking at, or the last one
(define (stop)
  (define document (current))
  (define job
    (or
      (find jobs (fn (job) (= job.content document.buffer)))
      (and (busy?) (first jobs))))
  (if job (process.stop job.task) (say "nothing is running")))

; stops every command
(define (stop-all)
  (for (job jobs)
    (process.stop job.task)))
