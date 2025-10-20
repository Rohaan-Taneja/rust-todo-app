"use client";
import React, { useEffect, useState } from "react";
import axios from "axios";

export default function TodoApp() {
  const [todos, setTodos] = useState([]);
  const [newTodo, setNewTodo] = useState("");
  const [editingTodo, setEditingTodo] = useState(null);
  const [editedTitle, setEditedTitle] = useState("");
  const [completed , setcompleted] = useState(Boolean);


  // Fetch all todos
  const fetchTodos = async () => {
    try {
      const res = await axios.get(`${process.env.NEXT_PUBLIC_BACKEND_ADDRESS}/get-todos`);
      console.log("this is the todos", res.data);

      setTodos(res.data);
    } catch (err) {
      console.error("Error fetching todos:", err);
    }
  };

  useEffect(() => {
    fetchTodos();
  }, []);

  // Create new todo
  const createTodo = async () => {
    if (!newTodo.trim()) return alert("Please enter a todo title!");
    try {
      await axios.post(`${process.env.NEXT_PUBLIC_BACKEND_ADDRESS}/create-todo`, {
        title: newTodo,
        completed : false
      });
      setNewTodo("");
      fetchTodos();
    } catch (err) {
      console.error("Error creating todo:", err);
    }
  };

  // Delete todo
  const deleteTodo = async (id) => {
    if (!confirm("Are you sure you want to delete this todo?")) return;
    try {
      await axios.delete(`${process.env.NEXT_PUBLIC_BACKEND_ADDRESS}/delete-todo/${id}`);
      fetchTodos();
    } catch (err) {
      console.error("Error deleting todo:", err);
    }
  };

  // Edit / Save todo
  const startEdit = (todo) => {
    setEditingTodo(todo.id);
    setcompleted(todo.completed);
    setEditedTitle(todo.title);
  };

  const saveEdit = async (id) => {
    try {
      await axios.put(`${process.env.NEXT_PUBLIC_BACKEND_ADDRESS}/update-todo/${id}`, {
        title: editedTitle,
        completed : completed
      });
      setEditingTodo(null);
      setEditedTitle("");
      fetchTodos();
    } catch (err) {
      console.error("Error updating todo:", err);
    }
  };

  // Toggle completed
  const toggleCompleted = async (todo) => {
    try {
      await axios.put(`${process.env.NEXT_PUBLIC_BACKEND_ADDRESS}/update-todo/${todo.id}`, {
        title : todo.title,
        completed: !todo.completed,
      });
      fetchTodos();
    } catch (err) {
      console.error("Error updating todo status:", err);
    }
  };

  // Inline styles
  const styles = {
    container: {
      maxWidth: "600px",
      margin: "30px auto",
      padding: "20px",
      border: "1px solid #ccc",
      borderRadius: "10px",
      boxShadow: "0 0 10px rgba(0,0,0,0.1)",
      fontFamily: "Arial, sans-serif",
    },
    title: {
      textAlign: "center",
      fontSize: "24px",
      fontWeight: "bold",
      marginBottom: "20px",
    },
    inputRow: {
      display: "flex",
      gap: "10px",
      marginBottom: "20px",
      flexWrap: "wrap",
    },
    input: {
      flex: 1,
      padding: "10px",
      fontSize: "16px",
      borderRadius: "5px",
      border: "1px solid #aaa",
    },
    button: {
      padding: "10px 15px",
      backgroundColor: "#007bff",
      color: "#fff",
      border: "none",
      borderRadius: "5px",
      cursor: "pointer",
      fontSize: "16px",
    },
    todoList: {
      listStyle: "none",
      padding: 0,
    },
    todoItem: {
      display: "flex",
      alignItems: "center",
      justifyContent: "space-between",
      borderBottom: "1px solid #eee",
      padding: "10px 0",
      flexWrap: "wrap",
    },
    todoText: (completed) => ({
      flex: 1,
      marginLeft: "10px",
      textDecoration: completed ? "line-through" : "none",
      color: completed ? "#777" : "#000",
    }),
    actionButtons: {
      display: "flex",
      gap: "8px",
    },
  };

  return (
    <div style={styles.container}>
      <h1 style={styles.title}>📝 Simple Todo App</h1>

      {/* Create Todo */}
      <div style={styles.inputRow}>
        <input
          type="text"
          style={styles.input}
          placeholder="Enter a new todo..."
          value={newTodo}
          onChange={(e) => setNewTodo(e.target.value)}
        />
        <button style={styles.button} onClick={createTodo}>
          Add Todo
        </button>
      </div>

      {/* Todo List */}
      <ul style={styles.todoList}>
        {Object.entries(todos).map(([id, todo]) => (
          <li key={id} style={styles.todoItem}>
            <input
              type="checkbox"
              checked={todo.completed}
              onChange={() => toggleCompleted(todo)}
            />

            {editingTodo === todo.id ? (
              <>
                <input
                  type="text"
                  value={editedTitle}
                  onChange={(e) => setEditedTitle(e.target.value)}
                  style={styles.input}
                />
                <div style={styles.actionButtons}>
                  <button
                    style={styles.button}
                    onClick={() => saveEdit(todo.id)}
                  >
                    Save
                  </button>
                  <button
                    style={{ ...styles.button, backgroundColor: "#6c757d" }}
                    onClick={() => setEditingTodo(null)}
                  >
                    Cancel
                  </button>
                </div>
              </>
            ) : (
              <>
                <span style={styles.todoText(todo.completed)}>
                  {todo.title}
                </span>
                <div style={styles.actionButtons}>
                  <button
                    style={{ ...styles.button, backgroundColor: "#28a745" }}
                    onClick={() => startEdit(todo)}
                  >
                    Edit
                  </button>
                  <button
                    style={{ ...styles.button, backgroundColor: "#dc3545" }}
                    onClick={() => deleteTodo(todo.id)}
                  >
                    Delete
                  </button>
                </div>
              </>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}
