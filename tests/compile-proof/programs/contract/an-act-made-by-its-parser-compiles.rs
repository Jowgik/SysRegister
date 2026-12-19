// expect: compiles
// The one way to an act: the parser of `POST /v1/walls/{wall}/acts`, from the body's bytes, the path's wall and the platform wall.
pub fn right(body: &[u8], wall: base::id::Uuid, platform: base::id::Uuid) -> Result<contract::wire::Act, contract::refusal::Refusal> {
    contract::wire::Act::parse(body, wall, platform)
}
