# ZAP Scanning Report

ZAP by [Checkmarx](https://checkmarx.com/).


## Summary of Alerts

| Risk Level | Number of Alerts |
| --- | --- |
| High | 0 |
| Medium | 1 |
| Low | 1 |
| Informational | 4 |




## Insights

| Level | Reason | Site | Description | Statistic |
| --- | --- | --- | --- | --- |
| Info | Informational | http://host.docker.internal:4010 | Percentage of responses with status code 2xx | 32 % |
| Info | Informational | http://host.docker.internal:4010 | Percentage of responses with status code 4xx | 67 % |
| Info | Informational | http://host.docker.internal:4010 | Percentage of endpoints with content type application/json | 11 % |
| Info | Informational | http://host.docker.internal:4010 | Percentage of endpoints with content type application/problem+json | 82 % |
| Info | Informational | http://host.docker.internal:4010 | Percentage of endpoints with method GET | 50 % |
| Info | Informational | http://host.docker.internal:4010 | Percentage of endpoints with method POST | 50 % |
| Info | Informational | http://host.docker.internal:4010 | Count of total endpoints | 34    |







## Alerts

| Name | Risk Level | Number of Instances |
| --- | --- | --- |
| Cross-Domain Misconfiguration | Medium | Systemic |
| X-Content-Type-Options Header Missing | Low | 4 |
| A Client Error response code was returned by the server | Informational | 33 |
| Non-Storable Content | Informational | 1 |
| Session Management Response Identified | Informational | 1 |
| Storable and Cacheable Content | Informational | 5 |




## Alert Detail



### [ Cross-Domain Misconfiguration ](https://www.zaproxy.org/docs/alerts/10098/)



##### Medium (Medium)

### Description

Web browser data loading may be possible, due to a Cross Origin Resource Sharing (CORS) misconfiguration on the web server.

* URL: http://host.docker.internal:4010/api/comptoir/moi
  * Node Name: `http://host.docker.internal:4010/api/comptoir/moi`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: `Access-Control-Allow-Origin: *`
  * Other Info: `The CORS misconfiguration on the web server permits cross-domain read requests from arbitrary third party domains, using unauthenticated APIs on this domain. Web browser implementations do not permit arbitrary third parties to read the response from authenticated APIs, however. This reduces the risk somewhat. This misconfiguration could be used by an attacker to access data that is available in an unauthenticated manner, but which uses some other form of security, such as IP address white-listing.`
* URL: http://host.docker.internal:4010/api/comptoir/deconnexion
  * Node Name: `http://host.docker.internal:4010/api/comptoir/deconnexion`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `Access-Control-Allow-Origin: *`
  * Other Info: `The CORS misconfiguration on the web server permits cross-domain read requests from arbitrary third party domains, using unauthenticated APIs on this domain. Web browser implementations do not permit arbitrary third parties to read the response from authenticated APIs, however. This reduces the risk somewhat. This misconfiguration could be used by an attacker to access data that is available in an unauthenticated manner, but which uses some other form of security, such as IP address white-listing.`
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `Access-Control-Allow-Origin: *`
  * Other Info: `The CORS misconfiguration on the web server permits cross-domain read requests from arbitrary third party domains, using unauthenticated APIs on this domain. Web browser implementations do not permit arbitrary third parties to read the response from authenticated APIs, however. This reduces the risk somewhat. This misconfiguration could be used by an attacker to access data that is available in an unauthenticated manner, but which uses some other form of security, such as IP address white-listing.`
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/demande-validation
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/demande-validation ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `Access-Control-Allow-Origin: *`
  * Other Info: `The CORS misconfiguration on the web server permits cross-domain read requests from arbitrary third party domains, using unauthenticated APIs on this domain. Web browser implementations do not permit arbitrary third parties to read the response from authenticated APIs, however. This reduces the risk somewhat. This misconfiguration could be used by an attacker to access data that is available in an unauthenticated manner, but which uses some other form of security, such as IP address white-listing.`
* URL: http://host.docker.internal:4010/api/comptoir/recherche
  * Node Name: `http://host.docker.internal:4010/api/comptoir/recherche ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `Access-Control-Allow-Origin: *`
  * Other Info: `The CORS misconfiguration on the web server permits cross-domain read requests from arbitrary third party domains, using unauthenticated APIs on this domain. Web browser implementations do not permit arbitrary third parties to read the response from authenticated APIs, however. This reduces the risk somewhat. This misconfiguration could be used by an attacker to access data that is available in an unauthenticated manner, but which uses some other form of security, such as IP address white-listing.`

Instances: Systemic


### Solution

Ensure that sensitive data is not available in an unauthenticated manner (using IP address white-listing, for instance).
Configure the "Access-Control-Allow-Origin" HTTP header to a more restrictive set of domains, or remove all CORS headers entirely, to allow the web browser to enforce the Same Origin Policy (SOP) in a more restrictive manner.

### Reference


* [ https://vulncat.fortify.com/en/detail?category=HTML5&subcategory=Overly%20Permissive%20CORS%20Policy ](https://vulncat.fortify.com/en/detail?category=HTML5&subcategory=Overly%20Permissive%20CORS%20Policy)


#### CWE Id: [ 264 ](https://cwe.mitre.org/data/definitions/264.html)


#### WASC Id: 14

#### Source ID: 3

### [ X-Content-Type-Options Header Missing ](https://www.zaproxy.org/docs/alerts/10021/)



##### Low (Medium)

### Description

The Anti-MIME-Sniffing header X-Content-Type-Options was not set to 'nosniff'. This allows older versions of Internet Explorer and Chrome to perform MIME-sniffing on the response body, potentially causing the response body to be interpreted and displayed as a content type other than the declared content type. Current (early 2014) and legacy versions of Firefox will use the declared content type (if one is set), rather than performing MIME-sniffing.

* URL: http://host.docker.internal:4010/api/comptoir/moi
  * Node Name: `http://host.docker.internal:4010/api/comptoir/moi`
  * Method: `GET`
  * Parameter: `x-content-type-options`
  * Attack: ``
  * Evidence: ``
  * Other Info: `This issue still applies to error type pages (401, 403, 500, etc.) as those pages are often still affected by injection issues, in which case there is still concern for browsers sniffing pages away from their actual content type.
At "High" threshold this scan rule will not alert on client or server error responses.`
* URL: http://host.docker.internal:4010/api/comptoir/connexion
  * Node Name: `http://host.docker.internal:4010/api/comptoir/connexion ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: `x-content-type-options`
  * Attack: ``
  * Evidence: ``
  * Other Info: `This issue still applies to error type pages (401, 403, 500, etc.) as those pages are often still affected by injection issues, in which case there is still concern for browsers sniffing pages away from their actual content type.
At "High" threshold this scan rule will not alert on client or server error responses.`
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance ()({code})`
  * Method: `POST`
  * Parameter: `x-content-type-options`
  * Attack: ``
  * Evidence: ``
  * Other Info: `This issue still applies to error type pages (401, 403, 500, etc.) as those pages are often still affected by injection issues, in which case there is still concern for browsers sniffing pages away from their actual content type.
At "High" threshold this scan rule will not alert on client or server error responses.`
* URL: http://host.docker.internal:4010/api/comptoir/recherche
  * Node Name: `http://host.docker.internal:4010/api/comptoir/recherche ()({code})`
  * Method: `POST`
  * Parameter: `x-content-type-options`
  * Attack: ``
  * Evidence: ``
  * Other Info: `This issue still applies to error type pages (401, 403, 500, etc.) as those pages are often still affected by injection issues, in which case there is still concern for browsers sniffing pages away from their actual content type.
At "High" threshold this scan rule will not alert on client or server error responses.`


Instances: 4

### Solution

Ensure that the application/web server sets the Content-Type header appropriately, and that it sets the X-Content-Type-Options header to 'nosniff' for all web pages.
If possible, ensure that the end user uses a standards-compliant and modern web browser that does not perform MIME-sniffing at all, or that can be directed by the web application/web server to not perform MIME-sniffing.

### Reference


* [ https://learn.microsoft.com/en-us/previous-versions/windows/internet-explorer/ie-developer/compatibility/gg622941(v=vs.85) ](https://learn.microsoft.com/en-us/previous-versions/windows/internet-explorer/ie-developer/compatibility/gg622941(v=vs.85))
* [ https://community.owasp.org/Security_Headers ](https://community.owasp.org/Security_Headers)


#### CWE Id: [ 693 ](https://cwe.mitre.org/data/definitions/693.html)


#### WASC Id: 15

#### Source ID: 3

### [ A Client Error response code was returned by the server ](https://www.zaproxy.org/docs/alerts/100000/)



##### Informational (High)

### Description

A response code of 404 was returned by the server.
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
* URL: http://host.docker.internal:4010/2960744741273425799
  * Node Name: `http://host.docker.internal:4010/2960744741273425799`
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
* URL: http://host.docker.internal:4010/api/7779322902498670391
  * Node Name: `http://host.docker.internal:4010/api/7779322902498670391`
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
* URL: http://host.docker.internal:4010/api/comptoir/5836970893621182864
  * Node Name: `http://host.docker.internal:4010/api/comptoir/5836970893621182864`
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
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/674005640460269124
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/674005640460269124`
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
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/227310648414865629
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/227310648414865629`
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
  * Evidence: `400`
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
  * Evidence: `400`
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
  * Evidence: `400`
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


Instances: 33

### Solution



### Reference



#### CWE Id: [ 388 ](https://cwe.mitre.org/data/definitions/388.html)


#### WASC Id: 20

#### Source ID: 4

### [ Non-Storable Content ](https://www.zaproxy.org/docs/alerts/10049/)



##### Informational (Medium)

### Description

The response contents are not storable by caching components such as proxy servers. If the response does not contain sensitive, personal or user-specific information, it may benefit from being stored and cached, to improve performance.

* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/demande-validation
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/demande-validation ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: `202`
  * Other Info: ``


Instances: 1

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

### [ Storable and Cacheable Content ](https://www.zaproxy.org/docs/alerts/10049/)



##### Informational (Medium)

### Description

The response contents are storable by caching components such as proxy servers, and may be retrieved directly from the cache, rather than from the origin server by the caching servers, in response to similar requests from other users. If the response data is sensitive, personal or user-specific, this may result in sensitive information being leaked. In some cases, this may even result in a user gaining complete control of the session of another user, depending on the configuration of the caching components in use in their environment. This is primarily an issue where "shared" caching servers such as "proxy" caches are configured on the local network. This configuration is typically found in corporate or educational environments, for instance.

* URL: http://host.docker.internal:4010/api/comptoir/moi
  * Node Name: `http://host.docker.internal:4010/api/comptoir/moi`
  * Method: `GET`
  * Parameter: ``
  * Attack: ``
  * Evidence: ``
  * Other Info: `In the absence of an explicitly specified caching lifetime directive in the response, a liberal lifetime heuristic of 1 year was assumed. This is permitted by rfc7234.`
* URL: http://host.docker.internal:4010/api/comptoir/connexion
  * Node Name: `http://host.docker.internal:4010/api/comptoir/connexion ()({identifiant,motDePasse})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: ``
  * Other Info: `In the absence of an explicitly specified caching lifetime directive in the response, a liberal lifetime heuristic of 1 year was assumed. This is permitted by rfc7234.`
* URL: http://host.docker.internal:4010/api/comptoir/deconnexion
  * Node Name: `http://host.docker.internal:4010/api/comptoir/deconnexion`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: ``
  * Other Info: `In the absence of an explicitly specified caching lifetime directive in the response, a liberal lifetime heuristic of 1 year was assumed. This is permitted by rfc7234.`
* URL: http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance
  * Node Name: `http://host.docker.internal:4010/api/comptoir/ordonnances/6f1c2a9e-4b7d-4e2a-9c3f-1d8e5b7a2c40/delivrance ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: ``
  * Other Info: `In the absence of an explicitly specified caching lifetime directive in the response, a liberal lifetime heuristic of 1 year was assumed. This is permitted by rfc7234.`
* URL: http://host.docker.internal:4010/api/comptoir/recherche
  * Node Name: `http://host.docker.internal:4010/api/comptoir/recherche ()({code})`
  * Method: `POST`
  * Parameter: ``
  * Attack: ``
  * Evidence: ``
  * Other Info: `In the absence of an explicitly specified caching lifetime directive in the response, a liberal lifetime heuristic of 1 year was assumed. This is permitted by rfc7234.`


Instances: 5

### Solution

Validate that the response does not contain sensitive, personal or user-specific information. If it does, consider the use of the following HTTP response headers, to limit, or prevent the content being stored and retrieved from the cache by another user:
Cache-Control: no-cache, no-store, must-revalidate, private
Pragma: no-cache
Expires: 0
This configuration directs both HTTP 1.0 and HTTP 1.1 compliant caching servers to not store the response, and to not retrieve the response (without validation) from the cache, in response to a similar request.

### Reference


* [ https://datatracker.ietf.org/doc/html/rfc7234 ](https://datatracker.ietf.org/doc/html/rfc7234)
* [ https://datatracker.ietf.org/doc/html/rfc7231 ](https://datatracker.ietf.org/doc/html/rfc7231)
* [ https://www.w3.org/Protocols/rfc2616/rfc2616-sec13.html ](https://www.w3.org/Protocols/rfc2616/rfc2616-sec13.html)


#### CWE Id: [ 524 ](https://cwe.mitre.org/data/definitions/524.html)


#### WASC Id: 13

#### Source ID: 3


