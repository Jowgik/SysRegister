//! Is the token key's shapes on the wire.

use crate::wire::Kind;
use crate::wire_types;
use zeroize::Zeroizing;

wire_types! {
    /// One issuer a token key trusts: its `iss` as its ID tokens name it, its `OpenID` Connect discovery document's https address, and
    /// the audience (the client id) its ID tokens must name.
    #[derive(Clone)]
    IssuerBody {
        issuer: String => Kind::Text("the issuer's iss, exactly as its ID tokens name it"),
        discovery: String => Kind::Text("the https address of the issuer's OpenID Connect discovery document"),
        audience: String => Kind::Text("the client id the issuer's ID tokens must name in aud"),
    }

    /// A token key as its wall holds it: its publishable id, the origins a sign-in may come from, the issuers it trusts and the role
    /// (a grant node of the wall) a user who signs in for the first time joins.
    TokenKeyBody {
        publishable: String => Kind::Id,
        origins: Vec<String> => Kind::TextList("an origin a sign-in may come from: scheme, host and port, as a browser sends Origin"),
        issuers: Vec<IssuerBody> => Kind::List(IssuerBody::schema),
        role: String => Kind::Id,
    }

    /// The body of `POST /v1/walls/{wall}/token-keys` and of `POST /v1/walls/{wall}/token-keys/{publishable}/settings`, which states the
    /// settings of a token key anew: the settings of a token key an agent of the wall asks for. The kind is the
    /// developer's own agent kind, whose `issuerFact` and `subjectFact` a user's start states; `subjectFact` is sensitive in it, so the
    /// engine seals it. `tokenFact` is another sensitive fact of the same kind: when it is named, the act that begins a device's key
    /// states the ID token the device signed in with, and the token key's agent holds the grant State beside its others. A grant node
    /// grants one operation, so a user of several operations joins several: `role` and `moreRoles`.
    AppUsersBody {
        origins: Vec<String> => Kind::TextList("an origin a sign-in may come from: scheme, host and port, as a browser sends Origin"),
        issuers: Vec<IssuerBody> => Kind::List(IssuerBody::schema),
        kind: String => Kind::Text("the name of the agent kind in force on the wall that a user is started under"),
        issuer_fact as "issuerFact": String => Kind::Id,
        subject_fact as "subjectFact": String => Kind::Id,
        token_fact as "tokenFact": Option<String> => Kind::OptionalId("the sensitive fact of the kind that keeps the ID token of each device's sign-in"),
        role: String => Kind::Id,
        more_roles as "moreRoles": Vec<String> => Kind::IdList("another grant node of the wall a user who signs in for the first time joins"),
    }

    /// A token key of a wall: its settings, and the public half of the front's own key for it, with the agent the key signs as. No
    /// secret is in it. The key signs nothing until acts of the wall start the agent, give it the grants Start, Join and `BeginKey`, join
    /// it to each role, and last begin the key.
    TokenKeyAnswer {
        publishable: String => Kind::Id,
        settings: AppUsersBody => Kind::Object(AppUsersBody::schema),
        agent: String => Kind::Id,
        origin: String => Kind::Id,
        key: String => Kind::Id,
        public: String => Kind::Base64("the 32 public bytes of the front's Ed25519 key for this token key"),
        standing: bool => Kind::Flag("true while the front's key is begun on the wall and not ended, so users can sign in"),
    }

    /// `GET /v1/walls/{wall}/token-keys`: every token key of the wall.
    TokenKeysAnswer {
        wall: String => Kind::Id,
        keys: Vec<TokenKeyAnswer> => Kind::List(TokenKeyAnswer::schema),
    }

    /// An app user's sign-in: the token key's publishable id, the ID token the developer's issuer gave and the device's public key.
    SignInBody {
        publishable: String => Kind::Id,
        token: Zeroizing<String> => Kind::Text("the OpenID Connect ID token, its nonce base64url(SHA-256(public))"),
        public: String => Kind::Base64("the 32 public bytes of the Ed25519 key the browser made"),
    }

    /// The answer of `POST /v1/walls/{wall}/sign-in`: where the device's key signs, so the browser signs the user's own acts and reads.
    SignedInAnswer {
        wall: String => Kind::Id,
        agent: String => Kind::Id,
        origin: String => Kind::Id,
        key: String => Kind::Id,
    }
}
