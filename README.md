# btctl

Bluetooth device scanner, connector, and audio tester with a web UI. Built for headless Linux boards like NanoPi R6C.

## What it does

- **Scan** — discover nearby Bluetooth devices
- **Connect** — pair and connect to audio devices (A2DP speakers/headphones)
- **Test** — play a test tone to verify the connection
- **Web UI** — manage everything from a browser

## Usage

```bash
btctl                    # start on port 3391
btctl --port 8081        # custom port
btctl --bind 127.0.0.1   # localhost only
```

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/scan` | Scan for nearby devices |
| GET | `/api/status` | Current connection status |
| POST | `/api/connect` | Connect to a device by address |
| POST | `/api/disconnect` | Disconnect current device |
| POST | `/api/test` | Play test tone on connected speaker |

## Build

```bash
cargo build --release
```

### Cross-compile for NanoPi R6C (aarch64)

```bash
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu
```

## Install on NanoPi

```bash
scp target/aarch64-unknown-linux-gnu/release/btctl nanopi:/usr/local/bin/
ssh nanopi 'sudo systemctl enable btctl'
```

## Requirements

- Linux with BlueZ 5.x
- D-Bus system bus access
- PulseAudio or PipeWire (for audio test)

## License

MIT
