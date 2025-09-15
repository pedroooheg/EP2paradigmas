use mlua::prelude::*;
use parking_lot::Mutex;
use std::{
    collections::HashMap,
    io::{self, BufRead},
    sync::Arc,
};

/// Banco em memória
#[derive(Clone, Default)]
struct Store(Arc<Mutex<HashMap<String, String>>>);

impl Store {
    fn set(&self, k: String, v: String) {
        self.0.lock().insert(k, v);
    }
    fn get(&self, k: &str) -> Option<String> {
        self.0.lock().get(k).cloned()
    }
}

/// Expondo o Store ao Lua
impl mlua::UserData for Store {
    fn add_methods<M: mlua::UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("get", |_, this, key: String| Ok(this.get(&key)));
        methods.add_method("set", |_, this, (key, val): (String, String)| {
            this.set(key, val);
            Ok(true)
        });
    }
}

/// Estruturas de retorno (sucesso/erro) vindas do Lua
#[derive(Debug)]
enum TransformResult {
    Success { value: Option<String> },
    Error { reason: String },
}

impl FromLua for TransformResult {
    fn from_lua(value: LuaValue, _lua: &Lua) -> LuaResult<Self> {
        match value {
            LuaValue::Table(t) => {
                let ok: bool = t.get("ok")?;
                if ok {
                    let v: Option<String> = t.get("value").unwrap_or(None);
                    Ok(TransformResult::Success { value: v })
                } else {
                    let reason: String =
                        t.get("error").unwrap_or_else(|_| "Erro não especificado".to_string());
                    Ok(TransformResult::Error { reason })
                }
            }
            other => Err(LuaError::FromLuaConversionError {
                from: other.type_name(),
                to: "TransformResult".to_string(),
                message: Some(
                    "Extensão deve retornar { ok=bool, value=string|nil, error=string|nil }"
                        .into(),
                ),
            }),
        }
    }
}

fn main() -> LuaResult<()> {
    // VM Lua e store
    let lua = Lua::new();
    let store = Store::default();

    // expõe STORE global para Lua (opcional, mas deixei)
    let globals = lua.globals();
    globals.set("STORE", store.clone())?;

    // carrega arquivo extensions.lua
    let code = std::fs::read_to_string("extensions.lua")
        .map_err(|e| LuaError::external(format!("Falha ao ler extensions.lua: {e}")))?;
    // >>> AQUI: set_name NÃO usa ?, depois executa o chunk
    let chunk = lua.load(&code).set_name("extensions.lua");
    chunk.exec()?;

    // pega a função dispatch do Lua
    let dispatch: LuaFunction = globals.get("dispatch")?;

    println!("KV pronto. Comandos:");
    println!("  ADD <chave> <valor>");
    println!("  GET <chave>");
    println!("Ctrl+D para sair.\n");

    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                eprintln!("ERR: leitura de linha: {e}");
                continue;
            }
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let mut parts = trimmed.splitn(3, ' ');
        let cmd = parts.next().unwrap().to_uppercase();
        match cmd.as_str() {
            "ADD" => {
                let key = match parts.next() {
                    Some(k) => k.to_string(),
                    None => {
                        eprintln!("ERR: faltou a chave");
                        continue;
                    }
                };
                let value = match parts.next() {
                    Some(v) => v.to_string(),
                    None => {
                        eprintln!("ERR: faltou o valor");
                        continue;
                    }
                };

                match call_dispatch(&dispatch, "ADD", Some(key), Some(value), store.clone()) {
                    Ok(TransformResult::Success { value }) => {
                        if let Some(v) = value {
                            println!("OK: {}", v);
                        } else {
                            println!("OK");
                        }
                    }
                    Ok(TransformResult::Error { reason }) => {
                        println!("ERR: {}", reason);
                    }
                    Err(e) => println!("ERR: {}", e),
                }
            }
            "GET" => {
                let key = match parts.next() {
                    Some(k) => k.to_string(),
                    None => {
                        eprintln!("ERR: faltou a chave");
                        continue;
                    }
                };

                match call_dispatch(&dispatch, "GET", Some(key), None, store.clone()) {
                    Ok(TransformResult::Success { value }) => {
                        if let Some(v) = value {
                            println!("{}", v);
                        } else {
                            println!("(nil)");
                        }
                    }
                    Ok(TransformResult::Error { reason }) => {
                        println!("ERR: {}", reason);
                    }
                    Err(e) => println!("ERR: {}", e),
                }
            }
            _ => {
                println!("ERR: comando inválido. Use ADD/GET");
            }
        }
    }

    Ok(())
}

fn call_dispatch(
    dispatch: &LuaFunction,
    command: &str,
    key: Option<String>,
    value: Option<String>,
    store: Store, // <- passamos o Store direto, sem buscar dos globals
) -> LuaResult<TransformResult> {
    // Tudo passa pelo Lua: dispatch(command, key, value, STORE)
    let args = (command.to_string(), key, value, store);
    let ret: TransformResult = dispatch.call(args)?;
    Ok(ret)
}
