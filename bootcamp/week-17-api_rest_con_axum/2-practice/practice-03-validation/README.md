# ✅ Práctica 03: Validación de Requests

## 📋 Objetivo

Implementar validación robusta de datos de entrada con mensajes de error descriptivos.

## 🎯 Requisitos

1. Validar campos requeridos
2. Validar formatos (email, longitudes)
3. Validar reglas de negocio (edad mínima, password fuerte)
4. Retornar errores estructurados en JSON
5. Usar códigos HTTP apropiados

## 🛠️ Pasos

Los modelos y las rutas ya están en `src/main.rs`. Completa:

1. `into_response` de `ApiError`: el formato de error está más abajo
2. `validate_registration`: acumula todos los errores, no solo el primero
3. `register` y `contact`

## ▶️ Ejecutar

```bash
docker compose run --rm -p 3000:3000 rust-dev cargo run -p practice-03-validation
```

## 🧪 Probar con curl

### Registro válido
```bash
curl -X POST http://localhost:3000/register \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Ana García",
    "email": "ana@ejemplo.com",
    "age": 25,
    "password": "MiPassword123"
  }'
```

### Nombre vacío (error)
```bash
curl -X POST http://localhost:3000/register \
  -H "Content-Type: application/json" \
  -d '{
    "name": "",
    "email": "ana@ejemplo.com",
    "age": 25,
    "password": "MiPassword123"
  }'
```

### Email inválido (error)
```bash
curl -X POST http://localhost:3000/register \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Ana",
    "email": "email-sin-arroba",
    "age": 25,
    "password": "MiPassword123"
  }'
```

### Menor de edad (error)
```bash
curl -X POST http://localhost:3000/register \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Ana",
    "email": "ana@ejemplo.com",
    "age": 15,
    "password": "MiPassword123"
  }'
```

### Password débil (múltiples errores)
```bash
curl -X POST http://localhost:3000/register \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Ana",
    "email": "ana@ejemplo.com",
    "age": 25,
    "password": "123"
  }'
```

### JSON malformado (error)
```bash
curl -X POST http://localhost:3000/register \
  -H "Content-Type: application/json" \
  -d 'esto no es json'
```

## 📝 Tests

```bash
docker compose run --rm rust-dev cargo test -p practice-03-validation
```

## 💡 Conceptos Clave

- **JsonRejection** - Capturar errores de parsing JSON
- **IntoResponse** - Implementar respuestas personalizadas
- **ErrorResponse** - Estructura de error estándar
- **Validación en capas** - Primero JSON, luego reglas de negocio

## 📊 Formato de Error

```json
{
  "error": "Validation error",
  "code": 400,
  "details": [
    "El nombre es requerido",
    "El email no tiene un formato válido"
  ]
}
```

## ✅ Criterios de Evaluación

- [ ] Validación de campos requeridos
- [ ] Validación de formato de email
- [ ] Validación de edad mínima
- [ ] Validación de password (longitud, mayúscula, número)
- [ ] Errores JSON estructurados
- [ ] Tests pasan
