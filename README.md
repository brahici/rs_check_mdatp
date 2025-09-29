# rs check mdatp

A rust version of a python script I created a while ago, to check the updates to MDATP in microsoft repositories.
I use if for keeping this AUR package [mdatp-bin](https://aur.archlinux.org/packages/mdatp-bin) up-to-date.

Note that it is very unlikely that you find this piece of software useful, anyways thanks for checking.

## Install

Either use `cargo build` or provided `Makefile`.

By default, install copies the binary to `/usr/local/bin`. Target directory can be overriden with `TARGET` variable.

```console
TARGET=~/local/.bin make install
[...]
```

## How it works?

A list of microsoft repositories for debian/ubuntu is configured in [check_mdatp.toml](check_mdatp.toml).
The program fetches the last version of mdatp from each of thoses repositories, select the higher version, and compares it with the local version (assuming you use mdatp; which I wish you don't).

## Example

```shell
# TARGET=~/.local/bin make install
[...]
# rs_check_mdatp check_mdatp.toml
### check mdatp version ###
[configuration=check_mdatp.toml]
[https://packages.microsoft.com/debian/10/prod/pool/main/m/mdatp/]
[https://packages.microsoft.com/debian/11/prod/pool/main/m/mdatp/]
[https://packages.microsoft.com/debian/12/prod/pool/main/m/mdatp/]
* latest available    : 101.25082.0003
* installed           : 101.25082.0003
```
