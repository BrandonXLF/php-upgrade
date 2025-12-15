# php-upgrade

Upgrade and manage PHP version-specific packages with ease.

## Features

### Package Management

Convenient wrapper functions around the `apt` and `dkpg` family of commands.

* `upgrade` - Upgrade all PHP version-specific APT packages
* `purge` - Purge all PHP version-specific APT packages by version
* `list-packages` - List all packages for a particular PHP version

### Configuration Management

* `ini-diff` - Compare php.ini for installed versions

### Version Retrieval

* `latest-ver` - Get the version number of the latest PHP release
* `installed-ver` - Get the currently installed PHP version number

## Building

`php-upgrade` is built using Cargo. See [Cargo's build command documentation](https://doc.rust-lang.org/cargo/commands/build-commands.html) for more info. Additionally, [cargo-deb](https://crates.io/crates/cargo-deb) is used to produce `.deb` files.
