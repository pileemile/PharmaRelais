# ZAP Scanning Report

ZAP by [Checkmarx](https://checkmarx.com/).


## Summary of Alerts

| Risk Level | Number of Alerts |
| --- | --- |
| High | 0 |
| Medium | 0 |
| Low | 0 |
| Informational | 3 |




## Insights

| Level | Reason | Site | Description | Statistic |
| --- | --- | --- | --- | --- |
| Info | Informational | http://host.docker.internal:4010 | Percentage of responses with status code 2xx | 11 % |
| Info | Informational | http://host.docker.internal:4010 | Percentage of responses with status code 4xx | 99 % |
| Info | Informational | http://host.docker.internal:4010 | Percentage of endpoints with content type application/json | 2 % |
| Info | Informational | http://host.docker.internal:4010 | Percentage of endpoints with content type application/problem+json | 94 % |
| Info | Informational | http://host.docker.internal:4010 | Percentage of endpoints with method GET | 50 % |
| Info | Informational | http://host.docker.internal:4010 | Percentage of endpoints with method POST | 50 % |
| Info | Informational | http://host.docker.internal:4010 | Count of total endpoints | 34    |







## Alerts

| Name | Risk Level | Number of Instances |
| --- | --- | --- |
| A Client Error response code was returned by the server | Informational | 36 |
| Non-Storable Content | Informational | Systemic |
| Session Management Response Identified | Informational | 1 |




## Alert Detail



### [ A Client Error response code was returned by the server ](https://www.zaproxy.org/docs/alerts/100000/)



##### Informational (High)

### Description

A response code of 401 was returned by the server.
This may indicate that the application is failing to handle unexpected input correctly.
Raised by the 'Alert on HTTP Response Code Error' script

* URL: http://host.docker.internal:4010
  * Node Name: `http://host.docker.internal:4010`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/
  * Node Name: `http://host.docker.internal:4010/`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/6759329722208092691
  * Node Name: `http://host.docker.internal:4010/6759329722208092691`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api
  * Node Name: `http://host.docker.internal:4010/api`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/
  * Node Name: `http://host.docker.internal:4010/api/`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/2065138892357718788
  * Node Name: `http://host.docker.internal:4010/api/2065138892357718788`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir
  * Node Name: `http://host.docker.internal:4010/api/comptoir`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/
  * Node Name: `http://host.docker.internal:4010/api/comptoir/`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/5092702826431525722
  * Node Name: `http://host.docker.internal:4010/api/comptoir/5092702826431525722`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/actuator/health
  * Node Name: `http://host.docker.internal:4010/api/comptoir/actuator/health`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/moi
  * Node Name: `http://host.docker.internal:4010/api/comptoir/moi`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `401`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/moi/
  * Node Name: `http://host.docker.internal:4010/api/comptoir/moi/`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/4138501066634793721
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/4138501066634793721`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/972649618461860953
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/972649618461860953`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/connexion
  * Node Name: `http://host.docker.internal:4010/api/comptoir/connexion ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `400`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/connexion
  * Node Name: `http://host.docker.internal:4010/api/comptoir/connexion ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `401`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/connexion
  * Node Name: `http://host.docker.internal:4010/api/comptoir/connexion ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `429`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/connexion/
  * Node Name: `http://host.docker.internal:4010/api/comptoir/connexion/ ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/deconnexion/
  * Node Name: `http://host.docker.internal:4010/api/comptoir/deconnexion/`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `401`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance/
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance/ ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/demande-validation
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/demande-validation ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `401`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/demande-validation/
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/demande-validation/ ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/recherche
  * Node Name: `http://host.docker.internal:4010/api/comptoir/recherche ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `401`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/recherche/
  * Node Name: `http://host.docker.internal:4010/api/comptoir/recherche/ ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/computeMetadata/v1/
  * Node Name: `http://host.docker.internal:4010/computeMetadata/v1/ ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/latest/meta-data/
  * Node Name: `http://host.docker.internal:4010/latest/meta-data/ ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/metadata/instance
  * Node Name: `http://host.docker.internal:4010/metadata/instance ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/metadata/v1
  * Node Name: `http://host.docker.internal:4010/metadata/v1 ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/opc/v1/instance/
  * Node Name: `http://host.docker.internal:4010/opc/v1/instance/ ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/opc/v2/instance/
  * Node Name: `http://host.docker.internal:4010/opc/v2/instance/ ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``
* URL: http://host.docker.internal:4010/openstack/latest/meta_data.json
  * Node Name: `http://host.docker.internal:4010/openstack/latest/meta_data.json ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `404`
  * Other Info: ``


Instances: 36

### Solution



### Reference



#### CWE Id: [ 388 ](https://cwe.mitre.org/data/definitions/388.html)


#### WASC Id: 20

#### Source ID: 4

### [ Non-Storable Content ](https://www.zaproxy.org/docs/alerts/10049/)



##### Informational (Medium)

### Description

The response contents are not storable by caching components such as proxy servers. If the response does not contain sensitive, personal or user-specific information, it may benefit from being stored and cached, to improve performance.

* URL: http://host.docker.internal:4010/api/comptoir/moi
  * Node Name: `http://host.docker.internal:4010/api/comptoir/moi`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `no-store`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/deconnexion
  * Node Name: `http://host.docker.internal:4010/api/comptoir/deconnexion`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `no-store`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `no-store`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/demande-validation
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/demande-validation ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `no-store`
  * Other Info: ``
* URL: http://host.docker.internal:4010/api/comptoir/recherche
  * Node Name: `http://host.docker.internal:4010/api/comptoir/recherche ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `no-store`
  * Other Info: ``

Instances: Systemic


### Solution

The content may be marked as storable by ensuring that the following conditions are satisfied:
The request method must be understood by the cache and defined as being cacheable ("GET", "HEAD", and "POST" are currently defined as cacheable)
The response status code must be understood by the cache (one of the 1XX, 2XX, 3XX, 4XX, or 5XX response classes are generally understood)
The "no-store" cache directive must not appear in the request or response header fields
For caching by "shared" caches such as "proxy" caches, the "private" response directive must not appear in the response
For caching by "shared" caches such as "proxy" caches, the "Authorization" header field must not appear in the request, unless the response explicitly allows it (using one of the "must-revalidate", "public", or "s-maxage" Cache-Control response directives)
In addition to the conditions above, at least one of the following conditions must also be satisfied by the response:
It must contain an "Expires" header field
It must contain a "max-age" response directive
For "shared" caches such as "proxy" caches, it must contain a "s-maxage" response directive
It must contain a "Cache Control Extension" that allows it to be cached
It must have a status code that is defined as cacheable by default (200, 203, 204, 206, 300, 301, 404, 405, 410, 414, 501).

### Reference


* [ https://datatracker.ietf.org/doc/html/rfc7234 ](https://datatracker.ietf.org/doc/html/rfc7234)
* [ https://datatracker.ietf.org/doc/html/rfc7231 ](https://datatracker.ietf.org/doc/html/rfc7231)
* [ https://www.w3.org/Protocols/rfc2616/rfc2616-sec13.html ](https://www.w3.org/Protocols/rfc2616/rfc2616-sec13.html)


#### CWE Id: [ 524 ](https://cwe.mitre.org/data/definitions/524.html)


#### WASC Id: 13

#### Source ID: 3

### [ Session Management Response Identified ](https://www.zaproxy.org/docs/alerts/10112/)



##### Informational (Medium)

### Description

The given response has been identified as containing a session management token. The 'Other Info' field contains a set of header tokens that can be used in the Header Based Session Management Method. If the request is in a context which has a Session Management Method set to "Auto-Detect" then this rule will change the session management to use the tokens identified.

* URL: http://host.docker.internal:4010/api/comptoir/connexion
  * Node Name: `http://host.docker.internal:4010/api/comptoir/connexion ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: `SESSION`
  * Attack: ``
  * Evidence: `SESSION`
  * Other Info: `cookie:SESSION`


Instances: 1

### Solution

This is an informational alert rather than a vulnerability and so there is nothing to fix.

### Reference


* [ https://www.zaproxy.org/docs/desktop/addons/authentication-helper/session-mgmt-id/ ](https://www.zaproxy.org/docs/desktop/addons/authentication-helper/session-mgmt-id/)



#### Source ID: 3


