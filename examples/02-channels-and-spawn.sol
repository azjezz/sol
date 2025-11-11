/**
 * Example 02: Channels and `spawn` (with Result)
 *
 * Demonstrates:
 * - `spawn` for "fire-and-forget" concurrent tasks.
 * - Using Channels (bounded) for communication.
 * - Explicit generic types: `Channel\bounded::<string>(...)`.
 * - Handling errors as values using `Result<T, E>`.
 * - Using `match` to deconstruct the `Result`.
 */

use namespace Sol\Channel;
use namespace Sol\IO;
use namespace Sol\Async;
use namespace Sol\DateTime;

use type Sol\Result\Result;

function main(): void {
    // Create a channel that can hold 10 strings.
    // Note the explicit generic type ::<string>.
    [$receiver, $sender] = Channel\bounded::<string>(10);

    // `spawn` a background task (a "receiver").
    spawn {
        while true {
            // receive() now returns a Result<string, ClosedChannelException>
            $result = $receiver->receive();

            match $result {
                Result::Ok($message) => IO\write_line("[Receiver] Got: {}", $message),
                Result::Error($error) => error: {
                    // This is expected when the sender closes the channel.
                    IO\write_error_line('[Receiver] Channel closed. Shutting down.');
                    break; // Exit the while loop
                }
            }
        }
    }

    // Run this in the main task (as the "sender")
    foreach 0..19 as $i {
        $sender->send("Message " . $i);
        IO\write_line("[Sender]   Sent message {}.", $i);
        // Sleep to simulate work and let the receiver run
        Async\sleep(DateTime\Duration::milliseconds(100));
    }

    IO\write_line("[Sender]   All messages sent. Closing channel.");
    $sender->close();
    IO\write_line("[Main]     Program finished.");
}