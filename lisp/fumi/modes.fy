(import fy/path)

(export Mode add-mode mode-for)

(struct Mode name extensions: [] rules: [] keys: {})

(define plain (Mode "text"))

(define modes [])

; adds a mode, which wins over the ones before it
(define (add-mode mode)
  (set! modes [mode & modes]))

; the mode for the file at a path
(define (mode-for name)
  (define extension (and name (path.extension name)))
  (or
    (find modes
      (fn (mode) (contains? mode.extensions extension)))
    plain))

(add-mode
  (Mode "fy"
    extensions: ["fy"]
    rules: [[r#""(\\.|[^"\\])*"?"# "string"]
            [";.*" "comment"]
            [r"(?:\()(define|fn|macro|struct|let|match|if|cond|when|unless|for|while|try|catch|finally|and|or|set!|with|import|export|begin)\b"
             "keyword"]
            [r"\b(true|false|nil)\b" "constant"]
            [r"[a-z][a-z0-9?!-]*:" "type"]
            [r"\b[A-Z][A-Za-z0-9]*\b" "type"]
            [r"\b[0-9][0-9_.]*\b" "constant"]]))

(add-mode
  (Mode "markdown"
    extensions: ["md"]
    rules: [["^#+ .*" "heading"]
            ["`[^`]*`" "string"]
            [r"\[[^\]]*\]\([^)]*\)" "function"]
            [r"^\s*[-*] " "keyword"]]))

(add-mode
  (Mode "rust"
    extensions: ["rs"]
    rules: [[r#""(\\.|[^"\\])*"?"# "string"]
            [r"'(\\.|[^'\\])'" "string"]
            ["//.*" "comment"]
            [r"\b(as|async|await|break|const|continue|crate|dyn|else|enum|extern|fn|for|if|impl|in|let|loop|match|mod|move|mut|pub|ref|return|self|Self|static|struct|super|trait|type|unsafe|use|where|while)\b"
             "keyword"]
            [r"\b(true|false|None|Some|Ok|Err)\b" "constant"]
            [r"\b[A-Z][A-Za-z0-9]*\b" "type"]
            [r"\b[a-z_][a-z0-9_]*!" "function"]
            [r"\b[0-9][0-9a-z_.]*\b" "constant"]]))
