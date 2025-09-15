# 🗄️ KV-Lua-Ext

Um banco de dados chave-valor **simples em memória**, feito em **Rust**, que delega toda a lógica de validação e transformação para **extensões em Lua**.  
Inspirado no estilo do Redis/Memcached, mas com suporte a validações customizadas via scripts.

---

## ⚙️ Funcionalidades

- **Dois comandos básicos**
  - `ADD chave valor` → adiciona dado no banco
  - `GET chave` → busca chave no banco
- **Extensões em Lua**
  - `cpf_*` → valida CPF (dígito verificador) no `ADD`, formata no `GET` para `000.000.000-00`.
  - `data_*` → valida data ISO8601 (`YYYY-MM-DD`) no `ADD`, formata no `GET` para `DD/MM/AAAA`.
- **Sistema extensível**: novas regras podem ser adicionadas editando apenas o arquivo `extensions.lua`.

---

## 📦 Instalação

### Pré-requisitos
- [Rust](https://www.rust-lang.org/tools/install) 1.70+
- Cargo (vem junto com o Rust)

### Passos
Clone o repositório e compile:

```bash
git clone https://github.com/pedroooheg/EP2paradigmas.git
cd EP2paradigmas
cargo build
```

Ou rode diretamente:

```bash
cargo run
```

---

## 📂 Estrutura do Projeto

```
kv_lua_ext/
│
├── src/
│   └── main.rs        # código Rust (engine do KV)
│
├── extensions.lua     # extensões de validação/formatação
│
├── Cargo.toml         # dependências e config do projeto
└── README.md          # este arquivo
```

---

## ▶️ Uso

Execute:

```bash
cargo run
```

Exemplo de sessão:

```
ADD cpf_zezinho 12345678909
OK: inserido (cpf válido)

GET cpf_zezinho
123.456.789-09

ADD data_nascimento_zezinho 2000-01-23
OK: inserido (data válida)

GET data_nascimento_zezinho
23/01/2000
```

---

## ❌ Exemplos de erro

```
ADD cpf_maria 11111111111
ERR: CPF inválido: use 11 dígitos sem formatação

ADD data_evento 2021-02-30
ERR: Data inválida: use ISO8601 (YYYY-MM-DD)
```

---

## 🛠️ Como estender

1. Abra o arquivo `extensions.lua`.
2. Crie novas regras para chaves com prefixos diferentes (`money_`, `cep_`, etc.).
3. Retorne sempre uma tabela padrão:
   ```lua
   { ok = true, value = "mensagem" }
   -- ou
   { ok = false, error = "motivo do erro" }
   ```

---

## 📖 Tecnologias usadas

- **Rust**
  - `mlua` (integração com a VM Lua embutida)
  - `parking_lot` (Mutex rápido e simples)
- **Lua**
  - Scripts para extensões (validação de CPF, formatação de datas, etc.)

---

## 👨‍💻 Autor

Projeto desenvolvido por **Pedro**  
Repositório: [EP2paradigmas](https://github.com/pedroooheg/EP2paradigmas)
