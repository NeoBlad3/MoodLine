# moodline

A tiny Rust CLI that forges moody one-liners from a compact Markov model.

## Description

`moodline` is a simple command-line application that generates short, moody sentences. It uses a Markov chain model trained on a small corpus of moody text (currently, Thomas Hardy's poem "The Convergence of the Twain").

## Building and Running

To build and run `moodline`, you'll need to have Rust and Cargo installed.

1.  Clone the repository.
2.  Navigate to the project directory:
    ```bash
    cd moodline
    ```
3.  Run the application:
    ```bash
    cargo run
    ```

This will compile the project and run it, printing a generated one-liner to the console.

### Example Output

```
her—so gaily great— A Shape of Ice, for the smart ship grew the opulent The Immanent Will that they seemed to
```

## `Cargo.lock`

This project includes a `Cargo.lock` file. This is intentional and ensures that builds are reproducible by locking the exact versions of all dependencies. It is recommended to commit this file for application projects.
