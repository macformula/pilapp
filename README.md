# MAC Formula PIL
Processor-in-the-loop tester to verify vehicle firmware after SIL tests

## Running the PIL
The PIL runs on a raspberry pi. Eventually, a microcontroller that the pi can use to talk to the DUT will be nice, but for 100Hz the pi works pretty well. (If we can get the pi and DUT 180 degrees out of sync then jitter will not matter given our current system).

The raspberry pi is provisioned by the following: https://github.com/macformula/nixos-images/. Make sure you read the instructions carefully, and check what system you are building on to avoid virtualization.

You do not need nix to build the pilapp itself, but it is useful.

## Further Development
Right now, the PIL is a pretty barebones gpio blinker. Eventually, we want to:
 * Drive CAN and other non-gpio peripherals
 * Flash the firmware automatically
 * Get time-constrained SIL working to simulate controllers, significantly lessening the onus on test writers