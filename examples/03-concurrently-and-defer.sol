use Sol\Async;
use Sol\IO;
use Sol\Shell;
use Sol\DateTime;
use Sol\File;

function main(): void {
    IO\write_line("--- Running `defer` example ---");

    $filename = "/tmp/sol_test_file.txt";

    try {
        $file = File\open_write_only($filename);
        defer $file->close();

        try {
            $file->writeAll("Hello from Sol! This file will be closed automatically.");

            IO\write_line("Wrote to dummy file: {}", $filename);
        } catch (File\Exception\ExceptionInterface $e) {
            IO\write_error_line("Failed to write to file: {}", $e->getMessage());
        }
    } catch (File\Exception\ExceptionInterface $e) {
        IO\write_error_line("Failed to open file: {}", $e->getMessage());
    }

    IO\write_line("\n--- Running `concurrently` example ---");

    $start = DateTime\Timestamp::monotonic();

    ($res_a, $res_b, $res_c) = concurrently {
        Shell\execute('sleep', vec['1']),
        Shell\execute('sh', vec['-c', 'sleep 0.5 && echo "Middle task finished"']),
        Shell\execute('sh', vec['-c', 'echo "Fastest task finished"']),
    };

    $duration = DateTime\Timestamp::monotonic()->since($start);

    IO\write_line("All concurrent tasks finished in {}.", $duration->toString(max_decimals: 2));
    IO\write_line("\nResults (may be out of order due to shell buffering):");
    IO\write_line("1. (sleep 1)    -> {:?}", $res_a);
    IO\write_line("2. (sleep 0.5)  -> {:?}", $res_b);
    IO\write_line("3. (echo)       -> {:?}", $res_c);
}
