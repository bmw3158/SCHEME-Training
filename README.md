# ``scheme-firmware``

> RIT Cleansnow SCHEME (Supervisor) Firmware for Hybrid Electric Snowmobile

## Software Target/Hardware Infomation
- Arm Lib:
    - ``` 
      rustup target add thumbv7em-none-eabihf
      ```
## Steps for flashing
1. Run ``cargo build --release`` for unhindered performance due to debug information
2. Flash the board using:
   ```
   cargo flash --release --chip STM32H743ZI --target thumbv7em-none-eabihf
   ```

# Setup Instructions

## Linux
### Ubuntu 18.04 or newer / Debian stretch or newer
1. Install Rust via rustup

   1. WSL and Unix
        ```
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
        ```
2. Verify Rust installation
   ```
   rustc -V
   ```
3. Install cargo-binutils and llvm-tools
   ```
   cargo install cargo-binutils
   rustup component add llvm-tools
   ```
4. Install cargo-generate
    ```
    cargo install cargo-generate
    ```
5. Install Arm GNU for linking
   ```
   sudo apt install gcc-arm-none-eabi
   ```
7. Install probe-rs (Linux, macOS)
    ```
    curl --proto '=https' --tlsv1.2 -LsSf https://github.com/probe-rs/probe-rs/releases/latest/download/probe-rs-tools-installer.sh | sh
    ```
   1. [Setup Linux udev rules in accordance to probe-rs]("https://probe.rs/docs/getting-started/probe-setup/#platform-specifics")
   2. Install [VScode probe-rs extension]("https://marketplace.visualstudio.com/items?itemName=probe-rs.probe-rs-debugger") for debugging
8. *WSL Only* - Install USBIPD-WIN according to the following site: https://learn.microsoft.com/en-us/windows/wsl/connect-usb and attach the USB device to WSL
   1. List attached USB devices, `usbipd list`
   2. Share the device to WSL, `usbipd bind --busid <busid>`
   3. Attach the device to WSL, `usbipd attach --wsl --busid <busid>`
   4. Verify the device is attached using, `lsusb`

## Initial Goal:

1. Stub out general progarm flow according to the following diagram

![state diagram here](./include/state_diagram.png)