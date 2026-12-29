(export bind lookup with-key)

(define global {})

; a keymap where some keys, such as `"ctrl-x ctrl-s"`, run a command
(define (with-key keymap keys command)
  (define [key & others] (split keys " "))
  (define inner (get keymap key nil))
  (put keymap key
    (if (empty? others)
      command
      (with-key (if (map? inner) inner {}) (join others " ") command))))

; makes some keys run a command
(define (bind keys command)
  (set! global (with-key global keys command)))

; the command for some keys, the keymap of those that may follow, or `nil`
(define (lookup keymap keys)
  (or (find-keys keymap keys) (find-keys global keys)))

(define (find-keys keymap keys)
  (fold keys keymap
    (fn (found key)
      (and (map? found) (get found key nil)))))
