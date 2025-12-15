# php-upgrade

Commands/scripts to upgrade and manage PHP version-specific packages with ease.

## Features

### Package Management

Convenient wrapper functions around the `apt` and `dkpg` family of commands.

* `upgrade` - Upgrade all PHP packages for a specific version
* `purge` - Purge all PHP packages for a specific version
* `list-packages` - List all installed packages for a specific PHP version

### Configuration Management

* `ini-diff` - Compare php.ini files for installed versions

### Version Retrieval

* `latest-ver` - Get the version number of the latest PHP release
* `installed-ver` - Get the currently installed PHP version number

## Building

`php-upgrade` is built using Cargo. See [Cargo's build command documentation](https://doc.rust-lang.org/cargo/commands/build-commands.html) for more info. Additionally, [cargo-deb](https://crates.io/crates/cargo-deb) is used to produce `.deb` files.
