# todo

A todo app built with [Bluetext](https://docs.bluetext.dev): a page in React, an api in Rust, a
Couchbase database, sign-in, and a command for the terminal. It is small on purpose, but everything
around the todos is set up the way a real product needs it: creating an account, signing in and out,
a forgotten password, and an api that only answers for the person who is signed in.

It is the app that the guide [Your first system](https://docs.bluetext.dev/using/first-system/)
builds step by step. Read that to see why each file is there.

| Part | What it does |
|---|---|
| [`web`](src/components/web) | The page. |
| [`api`](src/components/api) | The todos. |
| [`cli`](src/components/cli) | `todo`, the command. |
| [`couchbase`](components/couchbase) | Stores the todos. |
| [`auth`](https://github.com/bluetext-dev/auth) | Module: accounts and sign-in, with the Curity Identity Server. |
| [`gateway`](https://github.com/bluetext-dev/gateway) | Module: checks who is calling before the api is reached, and keeps the tokens away from the page. |
| [`communication`](https://github.com/bluetext-dev/communication) | Module: sends the mail. On your machine it catches it instead. |

## Run it

You need a Mac with Apple silicon or a Linux machine, with Git, a C compiler, Docker,
[Bun](https://bun.sh) and `jq`.

**1. Install `b`**, the Bluetext command, and let it install Rust, k3d, kubectl and mirrord:

```sh
curl -fsSL https://storage.googleapis.com/bluetext-releases/install.sh | sh
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
b machine install base build systems
```

The second line lets this terminal find `b`, and Rust once it's installed. If a new terminal doesn't
find them, put the line in your shell's profile.

If Git, a C compiler or Docker is missing, the third line tells you how to get it and ends with an
error. Docker has to be running, with at least 6 GB of memory and 15 GB of free disk, and nothing
else may use port 80. Run the line again until it answers `provided` for all three.

**2. Get the app:**

```sh
git clone https://github.com/bluetext-dev/todo.git
cd todo
```

On Linux, change `darwin-aarch64` in `components/cli/variants/main.toml` to your own platform:
`linux-aarch64` or `linux-x86_64`.

**3. Get a licence for Curity.** The Curity Identity Server is a commercial product and doesn't
start without a licence file. Its free 14-day trial covers everything in this app: sign up in
[Curity's developer portal](https://developer.curity.io/free-trial/) and download the licence there.
Save it here as `license.json`, which Git ignores, and store it:

```sh
jq '{License}' license.json | b secret set local todo/auth-curity/main/license/default
```

When the licence expires, get a new one, run the same line again and then `b deploy local`. Curity
also has a free Community Edition, which covers less. We haven't tested the app with it.

**4. Create the cluster.** You do this once. `b` asks for a key to a private image registry, but
this app only uses public images, so an empty key is enough:

```sh
key=~/.local/share/bluetext/registry/local-k3d-pull.json
mkdir -p "$(dirname "$key")"
[ -e "$key" ] || (umask 077 && echo '{}' > "$key")
b provision local
```

**5. Start the app:**

```sh
b deploy local
```

The first time takes several minutes, because it downloads the images and compiles everything. It
ends with `deploy local: succeeded` and gives you the prompt back, and the app keeps running in the
background.

The app uses names under `localhost`, such as `id.todo.localhost`. macOS 26 or later and most Linux
systems find them by themselves. On an older macOS, or if the browser or the command can't find the
server, add them once:

```sh
echo '127.0.0.1 id.todo.localhost todo--local--app.todo.localhost todo--local--communication-smtp.todo.localhost' | sudo tee -a /etc/hosts
```

Open **http://localhost:5187** and choose **Sign in**, then **Create account**. Any email address
will do, and the password needs at least 15 characters.

No mail leaves your machine. What the app sends, such as the link for a forgotten password, is at
**http://todo--local--communication-smtp.todo.localhost**.

The same list in the terminal, where the command is called `todo-dev` while you develop:

```sh
todo-dev login
todo-dev add "Read the guide"
todo-dev list
```

## Change it

Leave it running, change a file and save it. The page updates by itself, and `b` compiles and
restarts the api. If a change to the api has no effect, look for the compiler's error in
`~/.local/share/bluetext/deploys/todo--local/logs/supervisor.log`. After a change to a declaration,
such as a route or a shape, run `b deploy local` again.

The rules in `src/models` have tests, which need neither the database nor the cluster. `cargo test`
runs them, and the gateway's own tests with them.

`b undeploy local` stops the app and keeps the todos, and `b deploy local` starts it again.

After a restart of your machine or of Docker, the app doesn't come back by itself. Restart the
cluster, and take the app down before you deploy it again. This takes about two minutes and keeps
the todos too:

```sh
k3d cluster stop local
k3d cluster start local
b undeploy local
b deploy local
```

## Remove it

This deletes the app with all its data. Every Bluetext system on your machine runs in the same
cluster, so it deletes them all:

```sh
b undeploy local
k3d cluster delete local
docker buildx rm bluetext
docker volume rm bluetext-dev-modules-todo-web bluetext-mc-local-store
```

Then delete this folder, the command `~/.local/bin/todo-dev`, and `~/.local/share/todo-dev`, where
the command keeps its sign-in. To remove `b` as well, see
[Removing it](https://docs.bluetext.dev/using/install/#removing-it).

## License

This app is [MIT licensed](LICENSE), so you can use it as the start of your own. That covers this
repository only. `b` and the three modules are under the
[Business Source License 1.1](https://github.com/bluetext-dev/gateway/blob/main/LICENSE): free for
development, testing and evaluation, and free in production below EUR 1,000,000 in yearly revenue,
for non-profits and in education, but never for government bodies. The Curity Identity Server and
Couchbase have licences of their own.
