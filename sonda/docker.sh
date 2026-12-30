p(){ echo; echo "\$ $*"; "$@"; echo "[esito $?]"; }
docker version --format '{{.Client.Version}} {{.Server.Version}} api {{.Server.APIVersion}} min {{.Server.MinAPIVersion}}'
docker rmi -f $(docker images -q) >/dev/null 2>&1
docker pull -q alpine:3.20; docker pull -q busybox:1.36; docker pull -q hello-world
docker volume create dati >/dev/null; docker run --name fermo -v dati:/d alpine:3.20 sh -c 'dd if=/dev/zero of=/d/x bs=1M count=20 2>/dev/null'
printf 'FROM alpine:3.20\nRUN dd if=/dev/zero of=/x bs=1M count=30\n' > /tmp/Dockerfile; docker build -q -t mia -f /tmp/Dockerfile /tmp
api(){ python3 - "$@" <<'P'
import socket,sys
s=socket.socket(socket.AF_UNIX);s.connect('/var/run/docker.sock')
s.sendall(f"{sys.argv[1]} {sys.argv[2]} HTTP/1.0\r\nHost: docker\r\nContent-Length: 0\r\n\r\n".encode())
b=b''
while (x:=s.recv(65536)): b+=x
print(b.decode()[:int(sys.argv[3]) if len(sys.argv)>3 else 3500])
P
}
echo "=== API, HTTP/1.0 sul socket"; api GET /_ping; api GET /version 900; api GET /system/df 6000
echo "=== immagini"; api GET "/images/json?shared-size=true" 3000
ID=$(docker images -q busybox:1.36 --no-trunc); AL=$(docker images -q alpine:3.20 --no-trunc)
echo "=== toglie una immagine libera"; api DELETE "/images/$ID" 1500
echo "=== una immagine usata da un contenitore fermo"; api DELETE "/images/$AL" 800
echo "=== cache delle compilazioni"; api POST /build/prune 800
echo "=== contesto remoto"; p docker context inspect --format '{{.Endpoints.docker.Host}}'
DOCKER_HOST=tcp://192.0.2.1:2375 docker context inspect --format '{{.Endpoints.docker.Host}}'
p docker system df --format json
p docker volume ls
true
