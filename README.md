# php-upgrade

Upgrade and manage PHP version-specific packages with a single command.

For the most part, `php-upgrade` is a wrapper around the `apt` and `dkpg` family of commands.

## Features

### Package Management

* Upgrade all PHP version-specific APT packages
* Purge all PHP version-specific APT packages by version
* List all packages for a particular PHP version

### Configuration Management

* Compare php.ini for installed versions

### Version Retrieval

* Get the currently installed PHP version number
* Get the version number of the latest PHP release

## Building

`php-upgrade` is built using Cargo. See [Cargo's build command documentation](https://doc.rust-lang.org/cargo/commands/build-commands.html) for more info. Additionally, [cargo-deb](https://crates.io/crates/cargo-deb) is used to produce `.deb` files.
