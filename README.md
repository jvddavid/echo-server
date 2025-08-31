# Echo Server

Um servidor HTTP básico em Rust que imprime no console os headers e o body de toda requisição recebida.

## Como executar

### Localmente

```bash
cargo run
```

O servidor rodará em http://127.0.0.1:3000

### Com Docker

```bash
docker build -t echo-server .
docker run -p 3000:3000 echo-server
```

## Funcionalidades

- Recebe qualquer requisição HTTP
- Imprime todos os headers no console
- Imprime o body da requisição no console
- Responde com "OK" para qualquer requisição
