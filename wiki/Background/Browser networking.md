# Browser networking

---

**Browser networking** is how a game in a web page talks to a server or to other players. A WebSocket keeps one two-way connection open to a server over TCP, so every message arrives, in order. A WebRTC data channel can link two browsers directly and can drop or reorder messages, as UDP does, which suits fast game state. Before two browsers can connect, they must swap connection details through a server of the game's own choice, and when a router blocks a direct link, the data goes through a relay server.

**Contents**

- 1 WebSockets
- 2 WebRTC data channels
- 3 Getting past routers: NAT, STUN and TURN
- 4 Signaling
- 5 See also
- 6 References

## WebSockets

The WebSocket API opens a two-way session between the player's browser and a server, so the page can send messages and get answers without asking the server again and again.[1] The protocol, published as RFC 6455 in 2011, is an opening handshake followed by framed messages, carried over TCP.[2] The handshake is an HTTP Upgrade request, so it works with HTTP servers.[2]

The `WebSocket` interface has no backpressure: when messages arrive faster than the page can handle them, it fills the device's memory, uses all of the processor, or both.[1] Mozilla's documentation names the WebTransport API as the choice for that case, and notes that WebTransport can also deliver out of order and send unreliable datagrams.[1]

## WebRTC data channels

WebRTC is best known for audio and video calls, but it also gives peer-to-peer data channels, which a game can use for chat or for game state.[3] A reliable channel makes sure that every message arrives and in the order sent, as a TCP socket does; an unreliable channel makes neither promise, as a UDP socket does.[3] When a channel is made, the `ordered` option says whether order is kept, and either `maxRetransmits` or `maxPacketLifeTime`, but not both, limits how often or for how long a lost message is sent again.[4]

The standard for data channels, RFC 8831, carries them over SCTP, inside DTLS, inside UDP, which gives encryption and a way past NAT.[5] Its examples include a real-time game that sends positions and object state on unreliable channels and critical control data on a reliable one.[5] WebSockets and similar tools are made for talking to a server, while a data channel can go straight from one player to another, which can lower latency because there is no server in between.[4]

## Getting past routers: NAT, STUN and TURN

Most devices have no public address of their own. A router with Network Address Translation (NAT) has one public address and gives each device behind it a private one, and it turns each device's requests into its own address with a unique port.[6] Interactive Connectivity Establishment (ICE) is the framework that a browser uses to find a way to a peer through firewalls and NAT.[6]

A STUN server tells the browser its public address and whether the router lets peers reach it.[6] Some routers use symmetric NAT and accept connections only from peers that the device has already contacted.[6] Then the browser uses a TURN server, which relays all the data between the peers; this costs more, so it is used only when nothing else works.[6] Each peer lists its ways to connect, called ICE candidates, best first, and UDP candidates are preferred, though TCP is allowed when UDP is blocked.[7]

## Signaling

WebRTC cannot set up a connection without some server in the middle, called the signaling service, and the developer chooses what it is.[7] Through it, the first peer sends an offer, the second sends back an answer, and both describe their side of the connection in Session Description Protocol (SDP) format.[7][6] The guide on web.dev says that WebRTC still needs servers for signaling, and that a TURN server is needed only if a direct connection fails.[4]

## See also

- [[Netcode basics|Background/Netcode basics]]
- [[WebAssembly|Background/WebAssembly]]
- [[New browser features for games|Background/New browser features for games]]
- [[Sandboxing untrusted content|Background/Sandboxing untrusted content]]

## References

1. ["The WebSocket API (WebSockets)"](https://developer.mozilla.org/en-US/docs/Web/API/WebSockets_API). *MDN Web Docs*. Mozilla. Retrieved December 18, 2026.
2. Fette, I.; Melnikov, A. (December 2011). ["The WebSocket Protocol"](https://datatracker.ietf.org/doc/html/rfc6455). *IETF*. RFC 6455. Retrieved December 18, 2026.
3. Kligman, Alan. ["WebRTC data channels"](https://developer.mozilla.org/en-US/docs/Games/Techniques/WebRTC_data_channels). *MDN Web Docs*. Mozilla. Retrieved December 18, 2026.
4. Ristic, Dan; Dutton, Sam (February 4, 2014). ["Send data between browsers with WebRTC data channels"](https://web.dev/articles/webrtc-datachannels). *web.dev*. Retrieved December 18, 2026.
5. Jesup, R.; Loreto, S.; Tüxen, M. (January 2021). ["WebRTC Data Channels"](https://www.rfc-editor.org/rfc/rfc8831). *RFC Editor*. RFC 8831. Retrieved December 18, 2026.
6. ["Introduction to WebRTC protocols"](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API/Protocols). *MDN Web Docs*. Mozilla. Retrieved December 18, 2026.
7. ["WebRTC connectivity"](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API/Connectivity). *MDN Web Docs*. Mozilla. Retrieved December 18, 2026.
