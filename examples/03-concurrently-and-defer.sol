/**
 * Example 03: `concurrently` and `defer` (with Result)
 *
 * Demonstrates:
 * - `defer` for scope-exit resource cleanup.
 * - `concurrently` block to run multiple tasks.
 * - Using `Result<T, E>` for File I/O operations.
 * - Nested `match` expressions for handling multiple steps.
 */

use namespace Sol\Async;
use namespace Sol\IO;
use namespace Sol\Shell;
use namespace Sol\DateTime;
use namespace Sol\File;

use type Sol\Result\Result;

function main(): void {
    IO\write_line("--- Running `defer` example ---");

    // We'll write to a temporary file
    $filename = "/tmp/sol_test_file.txt";

    $file_result = File\open_write_only($filename);

    match $file_result {
        Result::Error($error) =>  IO\write_error_line("Failed to open file: {}", $error->getMessage()),
        Result::Ok($file) => success: {
            // `defer` is placed inside the success block
            // It will run when this `Ok` block goes out of scope.
            defer $file->close();

            $write_result = $file->writeAll("Hello from Sol! This file will be closed automatically.");

            // We must also check the result of the write operation
            match $write_result {
                Result::Ok(_) => IO\write_line("Wrote to dummy file: {}", $filename),
                Result::Error($error) => IO\write_error_line("Failed to write to file: {:?}"),
            }

            // $file->close() will be called automatically here.
        }
    }


    IO\write_line("\n--- Running `concurrently` example ---");

    $start = DateTime\Timestamp::monotonic();

    // `concurrently` runs all expressions at the same time and waits for
    // all of them to finish. It returns a tuple of their results.
    [$res_a, $res_b, $res_c] = concurrently {
        // These are all expressions that return a string
        Shell\execute('sleep', ['1']),
        Shell\execute('sh', ['-c', 'sleep 0.5 && echo "Middle task finished"']),
        Shell\execute('sh', ['-c', 'echo "Fastest task finished"']),
    }

    $duration = DateTime\Timestamp::monotonic()->since($start);

    IO\write_line("All concurrent tasks finished in {}.", $duration->toString(max_decimals: 2));
    IO\write_line("\nResults (may be out of order due to shell buffering):");
    IO\write_line("1. (sleep 1)    -> {:?}", $res_a);
    IO\write_line("2. (sleep 0.5)  -> {:?}", $res_b);
    IO\write_line("3. (echo)       -> {:?}", $res_c);
}
