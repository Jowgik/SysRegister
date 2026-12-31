// Every way a check of compile proof refuses. One enum, matched exhaustively: a control names the kind it
// expects, so a check that refuses for the wrong reason does not pass its control.
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShapeReason {
    UnitStruct,
    NoFields,
    NoVariants,
    Generic,
    Union,
    NameNotIdentifier,
    FieldUnreadable,
    CfgUnread,
}

impl fmt::Display for ShapeReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::UnitStruct => "a unit struct has no field to seal; anyone can make one",
            Self::NoFields => "a struct with no field has nothing to seal; anyone can make one",
            Self::NoVariants => "an enum with no variant holds no value",
            Self::Generic => "a generic type: the generator writes no program for it",
            Self::Union => "a union's fields are read only by code the bans refuse",
            Self::NameNotIdentifier => "the type's name is not an identifier (a macro writes it)",
            Self::FieldUnreadable => "a field or variant the scanner cannot read",
            Self::CfgUnread => "a field or variant under a cfg other than one feature: the scanner cannot tell whether the build holds it",
        };
        f.write_str(text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Io { what: String, error: String },
    Unlexable { file: String, why: String },
    Unbalanced { file: String },
    CrateUnreadable { dir: String, why: String },
    CrateBuildFailed { krate: String, output: String },
    DiagnosticUnreadable { line: String, error: String },
    TypeNotPublic { ty: String },
    TypeNotNameable { ty: String },
    ShapeNotGenerated { ty: String, why: ShapeReason },
    WrongProgramCompiled { ty: String, case: String },
    WrongProgramRefusedForAnotherReason { ty: String, case: String, expected: String, got: Vec<String> },
    CorrectProgramRefused { ty: String, got: Vec<String> },
    ProgramHeaderMalformed { file: String },
    SeedHeaderMalformed { seed: String },
    SeedNotRefused { seed: String, expected: String },
    SeedRefusedForAnotherReason { seed: String, expected: String, got: Vec<String> },
    CorrectSeedRefused { seed: String, got: Vec<String> },
    LintTableMissing { section: String },
    BanNotForbidden { ban: String, level: String },
    BanWithoutSeed { ban: String },
    RegisterLineMalformed { line: usize, text: String },
    DuplicateInvariant { id: String },
    TypeHomeNotEngineType { id: String, path: String },
    CheckFileMissing { id: String, file: String },
    CheckNotDeclared { id: String, file: String, name: String },
    MembersMissing { manifest: String },
    ListUnreadable { manifest: String, key: String },
    MemberRootUnchecked { member: String },
    MemberPatternUnsupported { member: String },
    MemberManifestMissing { member: String },
    MemberExcluded { member: String },
    PackageNotMember { dir: String },
    MetadataFailed { manifest: String, output: String },
    CrateNotInMetadata { manifest: String },
    DependencyNotBuilt { krate: String, dependency: String },
    ProgramCrateUnknown { file: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusalKind {
    Io,
    Unlexable,
    Unbalanced,
    CrateUnreadable,
    CrateBuildFailed,
    DiagnosticUnreadable,
    TypeNotPublic,
    TypeNotNameable,
    ShapeNotGenerated,
    WrongProgramCompiled,
    WrongProgramRefusedForAnotherReason,
    CorrectProgramRefused,
    ProgramHeaderMalformed,
    SeedHeaderMalformed,
    SeedNotRefused,
    SeedRefusedForAnotherReason,
    CorrectSeedRefused,
    LintTableMissing,
    BanNotForbidden,
    BanWithoutSeed,
    RegisterLineMalformed,
    DuplicateInvariant,
    TypeHomeNotEngineType,
    CheckFileMissing,
    CheckNotDeclared,
    MembersMissing,
    ListUnreadable,
    MemberRootUnchecked,
    MemberPatternUnsupported,
    MemberManifestMissing,
    MemberExcluded,
    PackageNotMember,
    MetadataFailed,
    CrateNotInMetadata,
    DependencyNotBuilt,
    ProgramCrateUnknown,
}

impl Refusal {
    #[must_use]
    pub const fn kind(&self) -> RefusalKind {
        match self {
            Self::Io { .. } => RefusalKind::Io,
            Self::Unlexable { .. } => RefusalKind::Unlexable,
            Self::Unbalanced { .. } => RefusalKind::Unbalanced,
            Self::CrateUnreadable { .. } => RefusalKind::CrateUnreadable,
            Self::CrateBuildFailed { .. } => RefusalKind::CrateBuildFailed,
            Self::DiagnosticUnreadable { .. } => RefusalKind::DiagnosticUnreadable,
            Self::TypeNotPublic { .. } => RefusalKind::TypeNotPublic,
            Self::TypeNotNameable { .. } => RefusalKind::TypeNotNameable,
            Self::ShapeNotGenerated { .. } => RefusalKind::ShapeNotGenerated,
            Self::WrongProgramCompiled { .. } => RefusalKind::WrongProgramCompiled,
            Self::WrongProgramRefusedForAnotherReason { .. } => RefusalKind::WrongProgramRefusedForAnotherReason,
            Self::CorrectProgramRefused { .. } => RefusalKind::CorrectProgramRefused,
            Self::ProgramHeaderMalformed { .. } => RefusalKind::ProgramHeaderMalformed,
            Self::SeedHeaderMalformed { .. } => RefusalKind::SeedHeaderMalformed,
            Self::SeedNotRefused { .. } => RefusalKind::SeedNotRefused,
            Self::SeedRefusedForAnotherReason { .. } => RefusalKind::SeedRefusedForAnotherReason,
            Self::CorrectSeedRefused { .. } => RefusalKind::CorrectSeedRefused,
            Self::LintTableMissing { .. } => RefusalKind::LintTableMissing,
            Self::BanNotForbidden { .. } => RefusalKind::BanNotForbidden,
            Self::BanWithoutSeed { .. } => RefusalKind::BanWithoutSeed,
            Self::RegisterLineMalformed { .. } => RefusalKind::RegisterLineMalformed,
            Self::DuplicateInvariant { .. } => RefusalKind::DuplicateInvariant,
            Self::TypeHomeNotEngineType { .. } => RefusalKind::TypeHomeNotEngineType,
            Self::CheckFileMissing { .. } => RefusalKind::CheckFileMissing,
            Self::CheckNotDeclared { .. } => RefusalKind::CheckNotDeclared,
            Self::MembersMissing { .. } => RefusalKind::MembersMissing,
            Self::ListUnreadable { .. } => RefusalKind::ListUnreadable,
            Self::MemberRootUnchecked { .. } => RefusalKind::MemberRootUnchecked,
            Self::MemberPatternUnsupported { .. } => RefusalKind::MemberPatternUnsupported,
            Self::MemberManifestMissing { .. } => RefusalKind::MemberManifestMissing,
            Self::MemberExcluded { .. } => RefusalKind::MemberExcluded,
            Self::PackageNotMember { .. } => RefusalKind::PackageNotMember,
            Self::MetadataFailed { .. } => RefusalKind::MetadataFailed,
            Self::CrateNotInMetadata { .. } => RefusalKind::CrateNotInMetadata,
            Self::DependencyNotBuilt { .. } => RefusalKind::DependencyNotBuilt,
            Self::ProgramCrateUnknown { .. } => RefusalKind::ProgramCrateUnknown,
        }
    }

    #[must_use]
    pub fn io(what: &str, error: &std::io::Error) -> Self {
        Self::Io { what: what.to_owned(), error: error.to_string() }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { what, error } => write!(f, "{what}: {error}"),
            Self::Unlexable { file, why } => write!(f, "{file}: cannot read its tokens: {why}"),
            Self::Unbalanced { file } => write!(f, "{file}: braces do not balance"),
            Self::CrateUnreadable { dir, why } => write!(f, "{dir}: {why}"),
            Self::CrateBuildFailed { krate, output } => write!(f, "crate {krate} does not build:\n{output}"),
            Self::DiagnosticUnreadable { line, error } => write!(f, "a compiler message is not readable ({error}): {line}"),
            Self::TypeNotPublic { ty } => {
                write!(f, "{ty} is not pub: no program outside its crate can name it, so the corpus cannot prove it sealed")
            }
            Self::TypeNotNameable { ty } => write!(f, "{ty} is declared inside a block: no program can name it"),
            Self::ShapeNotGenerated { ty, why } => write!(f, "{ty}: {why}"),
            Self::WrongProgramCompiled { ty, case } => {
                write!(f, "{ty}: the must-not-compile program `{case}` compiled; the type is loosened")
            }
            Self::WrongProgramRefusedForAnotherReason { ty, case, expected, got } => write!(
                f,
                "{ty}: the must-not-compile program `{case}` was refused, but not with {expected}; got: {}",
                got.join(" / ")
            ),
            Self::CorrectProgramRefused { ty, got } => {
                write!(f, "{ty}: the program that must compile was refused: {}", got.join(" / "))
            }
            Self::ProgramHeaderMalformed { file } => {
                write!(f, "named program {file}: its first line is not `// expect: compiles` or `// expect: <code> <fragment>`")
            }
            Self::SeedHeaderMalformed { seed } => {
                write!(f, "seed {seed}: its first line is not `// expect: clean` or `// expect: <code>`")
            }
            Self::SeedNotRefused { seed, expected } => write!(f, "seed {seed}: clippy passed it; expected {expected}"),
            Self::SeedRefusedForAnotherReason { seed, expected, got } => {
                write!(f, "seed {seed}: refused, but not with {expected}; got: {}", got.join(" / "))
            }
            Self::CorrectSeedRefused { seed, got } => write!(f, "seed {seed}: must pass, refused: {}", got.join(" / ")),
            Self::LintTableMissing { section } => write!(f, "Cargo.toml has no {section} table"),
            Self::BanNotForbidden { ban, level } => {
                write!(f, "ban {ban} is {level}, not forbid: an allow or expect attribute in source can switch it off")
            }
            Self::BanWithoutSeed { ban } => write!(f, "ban {ban} has no seeded program showing clippy refuses it"),
            Self::RegisterLineMalformed { line, text } => write!(
                f,
                "register line {line} is not `<id> | <source> | type <path>` or `<id> | <source> | check <file> <function>`: {text}"
            ),
            Self::DuplicateInvariant { id } => write!(f, "invariant {id} is registered twice"),
            Self::TypeHomeNotEngineType { id, path } => {
                write!(f, "invariant {id}: its home {path} is not a type of a checked engine crate")
            }
            Self::CheckFileMissing { id, file } => write!(f, "invariant {id}: check file {file} does not exist"),
            Self::CheckNotDeclared { id, file, name } => write!(f, "invariant {id}: {file} declares no function {name}"),
            Self::MembersMissing { manifest } => write!(f, "{manifest} has no [workspace] members list: no member can be read"),
            Self::ListUnreadable { manifest, key } => write!(f, "{manifest}: the [workspace] list `{key}` is not a closed array of strings"),
            Self::MemberRootUnchecked { member } => write!(
                f,
                "workspace member {member} is under no checked root (crates, lanes, prototypes) and no exempt one (tests, tools): its types would be missed"
            ),
            Self::MemberPatternUnsupported { member } => {
                write!(f, "workspace member {member}: only a path or a final `/*` is read; any other pattern could hide a package")
            }
            Self::MemberManifestMissing { member } => write!(f, "workspace member {member} has no Cargo.toml"),
            Self::MemberExcluded { member } => {
                write!(f, "workspace exclude {member} is under a checked root: an excluded package escapes the corpus")
            }
            Self::PackageNotMember { dir } => {
                write!(f, "{dir} holds a package that the workspace's members list does not name: its types would be missed")
            }
            Self::MetadataFailed { manifest, output } => write!(f, "cargo metadata of {manifest} failed:\n{output}"),
            Self::CrateNotInMetadata { manifest } => write!(f, "{manifest}: cargo metadata names no crate for this manifest"),
            Self::DependencyNotBuilt { krate, dependency } => {
                write!(f, "crate {krate}: its workspace dependency {dependency} left no library in the build, so no program can name it")
            }
            Self::ProgramCrateUnknown { file } => {
                write!(f, "named program {file}: its folder is no crate of the workspace, so no crate can be given to it")
            }
        }
    }
}
