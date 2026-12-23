# 📝 Práctica 02: CRUD de Usuarios

## 📋 Objetivo

Implementar una API REST completa con operaciones CRUD (Create, Read, Update, Delete) usando estado en memoria.

## 🎯 Requisitos

| Método | Ruta | Descripción |
|--------|------|-------------|
| GET | `/users` | Listar todos los usuarios |
| POST | `/users` | Crear nuevo usuario |
| GET | `/users/{id}` | Obtener usuario por ID |
| PUT | `/users/{id}` | Actualizar usuario |
| DELETE | `/users/{id}` | Eliminar usuario |

## 🛠️ Pasos

Los modelos y el estado ya están en `src/main.rs`. Completa:

1. `list_users` y `create_user`, y sus rutas en `create_app`
2. `get_user`, con 404 si no existe
3. `update_user`: los campos que no llegan conservan su valor
4. `delete_user`

## ▶️ Ejecutar

```bash
docker compose run --rm -p 3000:3000 rust-dev cargo run -p practice-02-crud
```

## 🧪 Probar con curl

```bash
# Listar usuarios (vacío inicialmente)
curl http://localhost:3000/users

# Crear usuario
curl -X POST http://localhost:3000/users \
  -H "Content-Type: application/json" \
  -d '{"name": "Ana García", "email": "ana@ejemplo.com"}'

# Crear otro usuario
curl -X POST http://localhost:3000/users \
  -H "Content-Type: application/json" \
  -d '{"name": "Carlos López", "email": "carlos@ejemplo.com"}'

# Listar usuarios (ahora con datos)
curl http://localhost:3000/users

# Obtener usuario específico
curl http://localhost:3000/users/1

# Actualizar usuario
curl -X PUT http://localhost:3000/users/1 \
  -H "Content-Type: application/json" \
  -d '{"name": "Ana García Ruiz", "active": false}'

# Eliminar usuario
curl -X DELETE http://localhost:3000/users/2

# Verificar eliminación (debe retornar 404)
curl http://localhost:3000/users/2
```

## 📝 Tests

```bash
docker compose run --rm rust-dev cargo test -p practice-02-crud
```

## 💡 Conceptos Clave

- **State<T>** - Estado compartido entre handlers
- **Arc<RwLock<T>>** - Datos mutables thread-safe
- **Json<T>** - Extractor y respuesta JSON
- **StatusCode** - Códigos HTTP (200, 201, 404, etc.)
- **Result<T, E>** - Manejo de errores en handlers

## ✅ Criterios de Evaluación

- [ ] Todas las operaciones CRUD funcionan
- [ ] Estado persiste entre requests
- [ ] Códigos HTTP correctos (201 al crear, 204 al eliminar)
- [ ] 404 cuando no encuentra usuario
- [ ] Tests pasan
