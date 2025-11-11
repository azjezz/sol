/**
 * Example 01: Hello, World & Fibonacci
 *
 * Demonstrates:
 * - Basic file structure and entry point (main).
 * - Standard library imports (use namespace).
 * - Function definitions with static type hints.
 * - Optional parentheses for `if` conditions.
 * - Implicit returns (omitting ';' on the last expression).
 * - Standard I/O for printing.
 */

use namespace Sol\IO;

// The `fib` function calculates the nth Fibonacci number.
// It uses an unparenthesized `if` condition and an implicit return.
function fib(int $n): int {
    if $n <= 1 {
        return $n;
    }

    // This is an implicit return.
    // No semicolon (;) means the result of this expression is returned.
    fib($n - 1) + fib($n - 2)
}

// The `main` function is the entry point for the program.
function main(): void {
    IO\write_line("Hello, World!");
    IO\write_line("---");

    $n = 10;
    $result = fib($n);
    IO\write_line("Fibonacci of {} is {}", $n, $result);

    // You can still use parentheses if you want.
    $n = 12;
    if ($n > 10) {
        IO\write_line("Fibonacci of {} is {}", $n, fib($n));
    }
}
