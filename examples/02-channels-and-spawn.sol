use Sol\Channel;
use Sol\IO;
use Sol\Async;
use Sol\DateTime;
use Sol\Range;

function main(): void {
    ($receiver, $sender) = Channel\bounded::<string>(10);

    spawn {
        while true {
            try {
                $result = $receiver->receive();

                IO\write_line("[Receiver] Successfully received a message.");
            } catch (Channel\ClosedChannelException $e) {
                IO\write_error_line('[Receiver] Channel closed exception caught. Shutting down.');
                break;
            }
        }
    }

    // Run this in the main task (as the "sender")
    foreach Range\between(0, 19) as $i {
        $sender->send("Message " . $i);
        IO\write_line("[Sender]   Sent message {}.", $i);
        Async\sleep(DateTime\Duration::milliseconds(100));
    }

    IO\write_line("[Sender]   All messages sent. Closing channel.");
    $sender->close();
    IO\write_line("[Main]     Program finished.");
}
