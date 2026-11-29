# API REST To Do List

## Description

Dans ce projet, vous trouverez l'implementation d'une API REST de gestion des taches en Rust.

## Lancer le projet 

```bash
cargo run
```
![alt text](cargo-run.png)
Le serveur écoute sur http://127.0.0.1:8080.

## Tests curl 

### Créer une tache 

```bash
Invoke-WebRequest -UseBasicParsing -Method Post -Uri http://127.0.0.1:8080/tasks -ContentType "application/json" -Body '{"desc":"Completer les projet api to do list"}'
```
![alt text](create-task.png)

### Consulter une tache 

```bash
curl.exe -i http://127.0.0.1:8080/tasks/1
```
![alt text](get-task.png)

### Completer une tache 

```bash
curl.exe -i -X POST http://127.0.0.1:8080/tasks/1
```
![alt text](complete-task.png)

### Supprimer une tache 

```bash
curl.exe -i -X DELETE http://127.0.0.1:8080/tasks/1
```
![alt text](delete-task.png)

#### Verification de la suppression

```bash
curl.exe -i http://127.0.0.1:8080/tasks
```
![alt text](verify-content-db.png)