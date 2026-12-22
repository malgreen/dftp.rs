# Distributed File Transfer Protocol - Rust Implementation

Distributed File Transfer Protocol (DFTP) is the subject, and output, of my master's thesis.

This repository contains multiple different things:

1. The reference implementation of DFTP, implemented as a Rust library (in [dftp](./dftp/)).

1. a CLI application, `dget`, that implements DFTP on top of UDP, using the library, for P2P file transfers, written in Rust (in [dget](./dget/)).

1. Testing scenarios using OCI containers (in [testing/containers](./testing/containers))

> [!NOTE]
> `dget` and the testing infrastructure may be moved to a separate repository at a later point.

## `dget` with a firewall

By default `dget` listens on the port: `59060`.
If a firewall is active on your system, this port should be opened for UDP access in order to allow the service to receive UDP packets.

## `dget` on macOS <!--maybe also on FreeBSD -->

macOS limits the size of UDP packets to `9216` bytes.
To change this, run the following in a terminal:

```sh
sudo sysctl -w net.inet.udp.maxdgram=65535
```

## Development

The project requires an installed Rust toolchain (e.g. installed with [Rustup](https://rustup.rs/)).
It is set up as a Cargo workspace (see [Cargo.toml](./Cargo.toml)), with two crates:

1. `dftp`

1. `dget`

## Testing

### Containers

In order to performs test scenarios using containers:

1. Enter the [testing/containers/](./testing/containers/) directory.

1. Build the container image with `just docker-build` (assuming Docker is the container engine).

1. Test a scenario by `up`'ing the corresponding scenario's compose file, i.e.:

    ```sh
    docker compose -f o2o/a.compose.yml up
    ```

### Results

Results from experiments (and approximations) are present in the `.csv` files in the [testing/results/data/](./testing/results/data/) directory, with corresponding graphs in the [testing/results/graphs/](./testing/results/graphs/) directory.

The Python scripts in [testing/results/scripts/](./testing/results/scripts/) can be used to create graphs, calculate averages, and calculate approximations of bytes transferred.


### Copyright notes

The `nasa_artemis_2_liftoff.mp4` video in the `testing/` directory is used for educational purposes.
