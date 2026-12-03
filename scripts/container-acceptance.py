#!/usr/bin/env python3
"""Disposable first-party hosted image and embedded RustFS qualification."""

import json
import secrets
import subprocess
import sys
import time
import urllib.error
import urllib.request
import uuid


image = sys.argv[1]
fixture = "jj-store-image-" + uuid.uuid4().hex[:12]
first = fixture + "-first"
second = fixture + "-second"
volume = fixture + "-data"
helper = "python:3.12-slim-bookworm"
public_url = "https://jj.ju.ma/"
operator = "jst1_" + secrets.token_hex(16) + "_" + secrets.token_hex(32)


def docker(*args, input=None, check=True):
    result = subprocess.run(
        ["docker", *args],
        input=input,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    if check and result.returncode:
        raise RuntimeError("Docker fixture action failed: " + result.stderr[-2000:])
    return result


def published_port(name):
    return docker("port", name, "8080/tcp").stdout.strip().rsplit(":", 1)[1]


def get(port, path):
    request = urllib.request.Request(
        f"http://127.0.0.1:{port}{path}",
        headers={
            "Host": "jj.ju.ma",
            "Origin": "https://jj.ju.ma",
            "X-JJ-Store-Protocol": "1",
        },
    )
    with urllib.request.urlopen(request, timeout=5) as response:
        return response.status, response.read()


def wait_ready(name):
    for _ in range(180):
        try:
            port = published_port(name)
            if get(port, "/")[0] == 200:
                return port
        except (OSError, RuntimeError, urllib.error.URLError):
            pass
        time.sleep(0.5)
    raise RuntimeError(
        "hosted image did not become ready: " + docker("logs", name).stderr[-4000:]
    )


def run(name, include_operator):
    args = [
        "run",
        "--detach",
        "--name",
        name,
        "--publish",
        "127.0.0.1::8080",
        "--read-only",
        "--tmpfs",
        "/tmp:rw,noexec,nosuid,size=64m",
        "--cap-drop",
        "ALL",
        "--security-opt",
        "no-new-privileges",
        "--mount",
        f"type=volume,src={volume},dst=/data",
        "--env",
        f"JJ_STORE_PUBLIC_URL={public_url}",
    ]
    if include_operator:
        args.extend(["--env", f"JJ_STORE_OPERATOR_TOKEN={operator}"])
    args.append(image)
    docker(*args)


try:
    metadata = json.loads(docker("image", "inspect", image).stdout)[0]
    assert metadata["Config"]["User"] == "65532:65532"
    assert metadata["Config"]["Entrypoint"] == ["/usr/local/bin/jj-store"]
    assert metadata["Config"]["Cmd"] == ["serve-hosted"]
    assert "8080/tcp" in metadata["Config"]["ExposedPorts"]
    assert "7443/tcp" not in metadata["Config"]["ExposedPorts"]
    environment = dict(
        value.split("=", 1) for value in metadata["Config"].get("Env", [])
    )
    assert environment["JJ_STORE_ACP_EXECUTABLE"] == "/usr/local/bin/lapis-acp"
    assert (
        environment["JJ_STORE_AGENT_JJ_EXECUTABLE"]
        == "/usr/local/bin/jj-store-jj"
    )
    assert docker("run", "--rm", image, "--version").stdout.strip().startswith(
        "jj-store "
    )
    docker(
        "run",
        "--rm",
        "--entrypoint",
        "/usr/local/bin/jj-store-jj",
        image,
        "store",
        "--help",
    )
    docker(
        "run",
        "--rm",
        "--entrypoint",
        "/usr/local/bin/lapis-acp",
        image,
        "--help",
    )

    docker("volume", "create", volume)
    run(first, True)
    port = wait_ready(first)
    assert get(port, "/help/")[0] == 200
    try:
        get(port, "/v1/repositories")
        raise AssertionError("credential-free API request unexpectedly succeeded")
    except urllib.error.HTTPError as error:
        assert error.code in (401, 403)
    bindings = json.loads(docker("inspect", first).stdout)[0]["NetworkSettings"][
        "Ports"
    ]
    assert set(bindings) == {"8080/tcp"}

    inspect_state = (
        """from pathlib import Path
text=Path('/state/jj-store/server.toml').read_text()
assert 'bind = \"0.0.0.0:8080\"' in text
assert 'public_url = \"https://jj.ju.ma/\"' in text
assert 'reverse_proxy = true' in text
assert 'mode = \"embedded-rustfs\"' in text
assert 'runtime_executable = \"/usr/local/bin/jj-store-rustfs\"' in text
assert 'address = \"127.0.0.1:0\"' in text
assert '[tls]' not in text
assert %r not in text
print(text)
"""
        % operator
    )
    first_config = docker(
        "run",
        "--rm",
        "--mount",
        f"type=volume,src={volume},dst=/state,readonly",
        helper,
        "python3",
        "-c",
        inspect_state,
    ).stdout

    docker("stop", "--time", "30", first)
    assert json.loads(docker("inspect", first).stdout)[0]["State"]["ExitCode"] == 0
    docker("rm", first)
    run(second, False)
    port = wait_ready(second)
    assert get(port, "/")[0] == 200
    second_config = docker(
        "run",
        "--rm",
        "--mount",
        f"type=volume,src={volume},dst=/state,readonly",
        helper,
        "python3",
        "-c",
        "from pathlib import Path;print(Path('/state/jj-store/server.toml').read_text())",
    ).stdout
    assert second_config == first_config
    docker("stop", "--time", "30", second)
    assert json.loads(docker("inspect", second).stdout)[0]["State"]["ExitCode"] == 0
    print(
        "Non-root/read-only hosted image, embedded RustFS, proxy HTTP, UI/Help and credential-free cold restart passed."
    )
finally:
    for container in [first, second]:
        docker("rm", "--force", container, check=False)
    docker("volume", "rm", volume, check=False)
