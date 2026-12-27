"""One read-only HTTPS contract. Never print configuration or remote output."""
import http.client, ipaddress, json, os, re, socket, ssl, sys
from urllib.parse import urlsplit


def endpoint(url):
    if not re.fullmatch(r'https://[a-zA-Z0-9.-]+(?:/[a-zA-Z0-9_./~-]*)?', url):
        raise ValueError
    uri = urlsplit(url)
    host = uri.hostname
    if not host or not re.fullmatch(r'(?:[a-z0-9-]+\.)+[a-z]{2,63}', host):
        raise ValueError
    addresses = socket.getaddrinfo(host,443,type=socket.SOCK_STREAM)
    for entry in addresses:
        address = ipaddress.ip_address(entry[4][0])
        if not address.is_global or address.is_multicast or address.is_reserved:
            raise ValueError
    return host, uri.path or '/', addresses[0][4][0]


def fetch(host, path, ip):
    # Connect to the checked address; verify TLS against the original hostname.
    with socket.create_connection((ip,443),timeout=8) as raw:
        with ssl.create_default_context().wrap_socket(raw,server_hostname=host) as conn:
            conn.sendall(f'GET {path} HTTP/1.1\r\nHost: {host}\r\nAccept: application/json\r\nConnection: close\r\n\r\n'.encode('ascii'))
            with http.client.HTTPResponse(conn) as res:
                res.begin()
                if res.status != 200 or res.headers.get_content_type() != 'application/json':
                    return res.status,b''
                return res.status,res.read(65537)


def accept(status, content):
    try:
        data=json.loads(content) if status==200 and len(content)<=65536 else None
        return isinstance(data,dict) and data.get('ok') is True
    except ValueError:
        return False


def check(url):
    if not url: return 'not configured'
    try:
        return 'passed' if accept(*fetch(*endpoint(url))) else 'contract failed'
    except Exception:
        return 'configuration or transport failed'


def snapshot(raw,slot,now):
    try:
        data=json.loads(raw)
        checked,probe=data['checked'],data['probe']
        if not slot or data['slot']!=slot or type(checked) is not int or type(probe) is not int:
            return 'invalid snapshot'
        if not 0<=now-checked<=3600:
            return 'expired snapshot'
        if data['state']=='ready' and data['ok'] is True and 0<=checked-probe<=900:
            return 'passed'
        return {'absent':'no measurement','stale':'stale probe','failed':'probe failed'}.get(data['state'],'invalid snapshot')
    except Exception:
        return 'invalid snapshot'


if __name__=='__main__':
    import time
    raw=os.environ.pop('READINESS_SNAPSHOT','')
    url=os.environ.pop('TEST_URL','')
    result=check(url) if url or not raw else snapshot(raw,os.environ.get('SLOT'),int(time.time()))
    print(result)
    with open(os.environ['GITHUB_STEP_SUMMARY'],'a') as summary:
        print('Test endpoint: '+result,file=summary)
    sys.exit(0 if result=='passed' else 1)
