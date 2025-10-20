use actix_cors::Cors;
use std::collections::{HashMap, hash_map};
use std::sync::Arc;
use std::{string, sync::Mutex};

use actix_web::{App, HttpResponse, HttpServer, Responder, web};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug)]
struct TodoItems {
    id: Uuid,
    title: String,
    completed: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

// we will get this data from the frontend

#[derive(Deserialize, Serialize)]
struct CreateTodo {
    title: String,
    completed: bool,
}

// we will update the tod from this
#[derive(Deserialize, Serialize)]
struct UpdateTodo {
    title: String,
    completed: bool,
}

// since rust is a multi threaded app
// so we are making our db/list_of_todos as mutual exclusive
// 1 thread at a time can do changes in the db
// mutex is creating this functionality , multiple threads cant chaange the db at the same time
struct AppState {
    todo_lists: Mutex<HashMap<Uuid, TodoItems>>,
}

const RES_ERROR_STRING: &str = "data got poisoned";

/**
 * actix will see web::data in input , so it upderstand that this endpoint requires this shared data ,
//  so it injects this shared data to this endpoint .
//  web::data<> => tel that this api requires global/shared app sate , so it injects that
 */
async fn get_todos(data: web::Data<AppState>) -> impl Responder {
    // if the shared data is already in use , this server will wait for that to finish and then gets the data
    // why it returns a result ?
    // becasue lets say the thread holding the lock , get into some trouble
    // this measn that shared data is in incomplete or halfway state , so we say that state is poisoned
    // so this error can happen , so thats why a result enum is returned , instead of directly a mutex
    let res = data.todo_lists.lock();

    match res {
        Ok(d) => {
            // this return type has responder as a trait implemented
            HttpResponse::Ok().json(&*d)
        }
        Err(e) => {
            println!("we are getting error in getting eths ahred data {e}");
            HttpResponse::InternalServerError()
                .body("some internal issue happened while getting the data")
        }
    }
}

/**
 * we get access of the shared data
 * we will get new json data from req , actix will convert that in type todoItems struct using serde
 * the it is wrapped around web::Json< our data in struct type>
 * to get it we need to call new_todo.into_iiner() to actually get the data
 */

async fn create_todo(
    todos: web::Data<AppState>,
    new_todo: web::Json<CreateTodo>,
) -> impl Responder {
    let todo_list = todos.todo_lists.lock();

    match todo_list {
        Ok(mut list) => {
            // if we get the list
            // 1) we will extract struct from json< our new todo struct data> wrapper
            // 2) we will create a new todo struct
            // 3) we will add new_todo (in struct format) to our state
            println!("I am here inside create todo");
            let n_todo = new_todo.into_inner();
            let todo_id = Uuid::new_v4();
            let new_todo_created = TodoItems {
                id: todo_id,
                title: n_todo.title,
                completed: n_todo.completed,
                created_at: Utc::now(),
                updated_at: Utc::now(),
            };

            list.insert(todo_id, new_todo_created);

            // giving back updated map to the frontend
            HttpResponse::Ok().json(&*list)
        }
        Err(err) => {
            println!(
                "we are getting error in  creating new todo , state is poisoned {}",
                err
            );
            HttpResponse::InternalServerError().body(RES_ERROR_STRING)
        }
    }
}

async fn update_todo(
    todos: web::Data<AppState>,
    todo_id: web::Path<Uuid>,
    update_todo: web::Json<UpdateTodo>,
) -> impl Responder {
    let todo_list = todos.todo_lists.lock();

    match todo_list {
        Ok(mut todo_vec) => {
            // wegot the updated todo
            // we have uuid and updated todo
            // so we have to find the todo from map via uuid
            // and update the title and completed status
            // and update_at status also
            // and then return updated list

            let update_data = update_todo.into_inner();

            if let Some(todo_item) = todo_vec.get_mut(&todo_id) {
                println!("we found the todo {:?}", todo_item);

                todo_item.title = update_data.title;
                todo_item.completed = update_data.completed;
                todo_item.updated_at = Utc::now();

                HttpResponse::Ok().json(&*todo_vec)
            }
            else {
                HttpResponse::NotFound().body("we did not found any todo of this id ")
            }
            
        }
        Err(e) => {
            println!("we are getting error in updating the todo {}", e);
            HttpResponse::InternalServerError().body(RES_ERROR_STRING)
        }
    }
}

async fn delete_todo(todo_list: web::Data<AppState>, todo_id: web::Path<Uuid>) -> impl Responder {
    let list = todo_list.todo_lists.lock();

    match list {
        Ok(mut list) => {
            // we haev to delete a todo from the list
            let res = list.remove(&todo_id);

            match res {
                Some(_) => HttpResponse::Ok().json(&*list),
                None => HttpResponse::NotFound().body("we did not found any todo with this id"),
            }
        }
        Err(e) => {
            println!("we are getting error in updating the todo {}", e);
            HttpResponse::InternalServerError().body(RES_ERROR_STRING)
        }
    }
}

// implement tokio runtime
// adding async and await functionality
// when main function is waiting for a tast , then runtime will put it aside and let other taska use thread
// when reply comes , then it put backs the task to the thread and continue
// this feature => efficiently using OS thread is async runtime or tokio , which is provided by arctix_web
// by adding arctix_Web::main macro , it will adding asyn await runtime environment to the main fn
// it will create multiple threads and it can handle thousands of req (1 thread can handle thousands of asyn reqs)
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Hello, world!");

    // we are registering our shared data to actix
    // so that it can shared between all the rewuired routes
    let shared_data = web::Data::new(AppState {
        todo_lists: Mutex::new(HashMap::new()),
    });

    // httpserver linked to a port
    // listen req on a port
    // rew given to app
    // app take care of handling , rerouting of req and their res
    HttpServer::new(move || {
        // 1_ allowing cors
        let cors = Cors::default().allow_any_origin().allow_any_method().allow_any_header();

        App::new()
            .wrap(cors)
            .app_data(shared_data.clone())
            .route("/get-todos", web::get().to(get_todos))
            .route("/update-todo/{id}", web::put().to(update_todo))
            .route("/create-todo", web::post().to(create_todo))
            .route("/delete-todo/{id}", web::delete().to(delete_todo))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await 
}
