workspace "lm-tools" "System context of the local lm-tools CLI collection." {

  model {
    user = person "User" "Runs the CLI tools or scripts that call them."

    lmtools = softwareSystem "lm-tools" "Nine local lm-* CLI tools in Rust (text, logs, SQLite, git/GitHub, model downloads, prompt routing, web pages, Markdown vault search/ask, policy audits) plus standalone diagram-gen." {
      tags "Element" "Software System" "Internal"
    }

    files = softwareSystem "Local files" "GGUF model files, SQLite databases (read-only), log files, scanned source files and TOML policy files on the local machine." {
      tags "Element" "External System"
    }

    vault = softwareSystem "Markdown vault" "Markdown documents and index built by md-indexer on the local machine." {
      tags "Element" "External System"
    }

    hf = softwareSystem "Hugging Face" "Download source for catalogued GGUF models over HTTPS." {
      tags "Element" "External System"
    }

    github = softwareSystem "GitHub" "Repositories, issues and pull requests managed through the git and gh command line programs." {
      tags "Element" "External System"
    }

    web = softwareSystem "Websites" "Pages fetched over HTTP or rendered with Chromium." {
      tags "Element" "External System"
    }

    mdmcp = softwareSystem "md-mcp" "External MCP server started as a child process by lm-vault; reads the Markdown vault index read-only and uses Ollama for hybrid retrieve and ask." {
      tags "Element" "External System"
    }

    ollama = softwareSystem "Ollama" "Local model server used by md-mcp for vectors in hybrid retrieve and ask." {
      tags "Element" "External System"
    }

    user -> lmtools "Runs" "CLI"
    lmtools -> files "Reads and writes (SQLite and scans read-only)" "Local files"
    lmtools -> hf "Downloads GGUF models from" "HTTPS"
    lmtools -> github "Manages issues and pull requests via" "git, gh"
    lmtools -> web "Fetches pages from" "HTTP, Chromium"
    lmtools -> mdmcp "Starts and calls over stdio (lm-vault)" "JSON-RPC 2.0 (MCP)"
    mdmcp -> vault "Reads the index read-only" "Local files"
    mdmcp -> ollama "Uses for retrieve and ask" "HTTP"
  }

  views {
    systemContext lmtools "SystemContext" "System Context – lm-tools" {
      include *
      autolayout tb
    }

    styles {
      element "Element" {
        background "#f5f5f5"
        color "#2d3142"
      }
      element "Person" {
        background "#f5f5f5"
        color "#2d3142"
      }
      element "Software System" {
        background "#eef3fb"
        color "#1d2433"
      }
      element "Internal" {
        background "#eef3fb"
        stroke "#2e5aa8"
        color "#1d2433"
      }
      element "External System" {
        background "#f7f7f7"
        stroke "#6b7280"
        color "#1d2433"
      }
    }
  }
}
