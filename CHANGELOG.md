# Changelog

## [0.7.7](https://github.com/casonadams/ripwire-rs/compare/v0.7.6...v0.7.7) (2026-12-19)


### Bug Fixes

* **quality-delta:** count a baseline reference only where the working tree would ([#46](https://github.com/casonadams/ripwire-rs/issues/46)) ([7d344b5](https://github.com/casonadams/ripwire-rs/commit/7d344b50ed43397d3ee3d2c02a6e65dbd04ed900))

## [0.7.6](https://github.com/casonadams/ripwire-rs/compare/v0.7.5...v0.7.6) (2026-12-18)


### Bug Fixes

* **clones:** verify SQL identity and guarded call shape ([47296f6](https://github.com/casonadams/ripwire-rs/commit/47296f60bc5fd369577bb5608492a23c297a1f19))
* **quality-delta:** skip generated Dart files and keep the baseline to what the crawl indexes ([#44](https://github.com/casonadams/ripwire-rs/issues/44)) ([9bab6c0](https://github.com/casonadams/ripwire-rs/commit/9bab6c0020bf2f831462be217f26d9b67aa66bc5))

## [0.7.5](https://github.com/casonadams/ripwire-rs/compare/v0.7.4...v0.7.5) (2026-12-10)


### Bug Fixes

* **rust:** never count a #[test] function as dead code ([df0c4a3](https://github.com/casonadams/ripwire-rs/commit/df0c4a3bef3009e8ada1553997ad0ea9d6ea0442))

## [0.7.4](https://github.com/casonadams/ripwire-rs/compare/v0.7.3...v0.7.4) (2026-12-10)


### Bug Fixes

* **clones:** drop SQL redefinitions and grade guarded calls as an idiom ([9cd4c6d](https://github.com/casonadams/ripwire-rs/commit/9cd4c6db7cfe2ff356d1479a8e1cdcf11d5961e2))

## [0.7.3](https://github.com/casonadams/ripwire-rs/compare/v0.7.2...v0.7.3) (2026-12-09)


### Bug Fixes

* accept a glob in --scope, fail on an unmatched scope, and tighten doc-drift ([#38](https://github.com/casonadams/ripwire-rs/issues/38)) ([ded68d5](https://github.com/casonadams/ripwire-rs/commit/ded68d5b054005e68c3079d441de5d1563ae03c8))

## [0.7.2](https://github.com/casonadams/ripwire-rs/compare/v0.7.1...v0.7.2) (2026-11-16)


### Bug Fixes

* **history:** skip shallow-boundary commits instead of failing the walk ([ebf3b12](https://github.com/casonadams/ripwire-rs/commit/ebf3b12904bd7e209cb4e38a936df1f8de923e0c))

## [0.7.1](https://github.com/casonadams/ripwire-rs/compare/v0.7.0...v0.7.1) (2026-11-13)


### Features

* **dead-code:** list name-scoped dead functions, and bind Python imports per name ([95dba2f](https://github.com/casonadams/ripwire-rs/commit/95dba2f8f902b21171be0a8edf0fc1494a345712))
* **gate:** a dynamic import reaches only the export names it uses ([bfdd668](https://github.com/casonadams/ripwire-rs/commit/bfdd6681ecf17668a63e73a72519a5d55c71ab05))
* **gate:** apply name scoping, local bindings and framework entrypoints to TypeScript ([06199fc](https://github.com/casonadams/ripwire-rs/commit/06199fc1a7bfc5b5ee36867eaffb0517a65637ec))
* **impact:** --impact=&lt;path&gt; lists the files that import an indexed file ([b7326c6](https://github.com/casonadams/ripwire-rs/commit/b7326c6789ded3a34c7853fb95fcc6142b85ea29))
* **resolve:** a name imported from an outside package is not an in-repo namesake ([d32cc74](https://github.com/casonadams/ripwire-rs/commit/d32cc74d9ba64d308fe7e734118f7b46d7977604))
* **sql:** calls of SQL functions inside embedded SQL strings are references ([344d754](https://github.com/casonadams/ripwire-rs/commit/344d754d501d990700b9e041ec0a30634ff80d42))
* **sql:** Python client.rpc("name") calls reference the SQL function ([0ebb1b6](https://github.com/casonadams/ripwire-rs/commit/0ebb1b690402493a8407682de2d0bc5bc7a88b1c))
* **sql:** rpc("name") calls reference the SQL function, and bound refs stay in their language ([8d4176a](https://github.com/casonadams/ripwire-rs/commit/8d4176a08ab8c33f30de4a8389fb34a6f1537013))


### Bug Fixes

* **deps:** Rust module declarations are containment, not coupling ([9f2afe3](https://github.com/casonadams/ripwire-rs/commit/9f2afe3cf7e97f4f2a5bd2da1f304a30d167a5c4))
* **for:** a task that is an indexed file path answers with that file ([a86041e](https://github.com/casonadams/ripwire-rs/commit/a86041efe3e730b2bd27753eefa3f24a8a24755a))
* **gate:** a call bound to another definition no longer keeps a same-named Python function alive ([28b2780](https://github.com/casonadams/ripwire-rs/commit/28b2780e38a55194878b0da09b6c26a20dfc9b5f))
* **gate:** a local definition of a name no longer keeps another file's symbol alive ([71a12b2](https://github.com/casonadams/ripwire-rs/commit/71a12b221d1710c9b9add1ba54293e528cb9695f))
* **gate:** a local variable or parameter of the same name no longer keeps a Python symbol alive ([92e73e4](https://github.com/casonadams/ripwire-rs/commit/92e73e42aba19d384659e9346876460029e9e953))
* **gate:** a renamed import keeps the imported definition alive ([ba3999b](https://github.com/casonadams/ripwire-rs/commit/ba3999b78b15153cca391737657bbedfad1c5f8b))
* **gate:** a variadic parameter counts as one in the params metric ([92a27e6](https://github.com/casonadams/ripwire-rs/commit/92a27e6efc5ed39d175cfbe61c2eadb8442e71f1))
* **gate:** scope let, const and catch bindings to their block in TypeScript ([446221a](https://github.com/casonadams/ripwire-rs/commit/446221ae8784e84988ef647a7f85236eb8f247a2))
* **gate:** the baseline dead set no longer revives symbols by unchanged-file names ([40db936](https://github.com/casonadams/ripwire-rs/commit/40db936d019944d72aca33bbb803013f5c1ef916))
* **js:** a function-valued const is a definition, not a shadowing local ([d2cc89e](https://github.com/casonadams/ripwire-rs/commit/d2cc89edc4e6e8cb2b561fda224ef6b0d1233d2f))
* **python:** bind calls through a from-imported submodule ([d0eeeaf](https://github.com/casonadams/ripwire-rs/commit/d0eeeaf3c11fbe6ffd1a255260d9d0bab5c1aebc))
* **python:** resolve relative levels and package-root imports, and scope dead-code names by import ([c280b8c](https://github.com/casonadams/ripwire-rs/commit/c280b8c421e138bdd0f0d584ad5a59ab4f744f07))
* **resolve:** a binding that sits on its own definition does not shadow it ([a9b8e88](https://github.com/casonadams/ripwire-rs/commit/a9b8e88ada53675ea16446b0b1b0b2ec22f918b2))
* **resolve:** a written import proves the only definition of a called name ([43def21](https://github.com/casonadams/ripwire-rs/commit/43def21d638c7b4dd33c863d5c43f133e56a47c0))
* **resolve:** a written path through a re-exporting module proves the call ([d11162f](https://github.com/casonadams/ripwire-rs/commit/d11162f882c619fe37281ba583a195b1aad64838))
* **rust:** count tree-sitter Node members as external surface ([a6d0eb6](https://github.com/casonadams/ripwire-rs/commit/a6d0eb6103b3bcadc7e1def17c61331e08ec1592))
* **rust:** resolve super chains and self at the module's own directory ([af7c310](https://github.com/casonadams/ripwire-rs/commit/af7c3101c6b789f4e2809ebe3083089557a00eee))
* **skills:** an empty or relative home never places skills in the working directory ([d8e0503](https://github.com/casonadams/ripwire-rs/commit/d8e0503c038d38fc1857029b7a689e346f83eca4))
* **sql:** a template interpolation in an embedded query holds no SQL calls ([e8e8d4f](https://github.com/casonadams/ripwire-rs/commit/e8e8d4f520e40eefb8fe842e547edf129f8fe162))
* **sqlx:** read tables behind interpolated prefixes, resolve vars-named models ([f285819](https://github.com/casonadams/ripwire-rs/commit/f28581975f49d94bc47396c1b5df0bef97ccf6ab))

## [0.7.0](https://github.com/casonadams/ripwire-rs/compare/v0.6.9...v0.7.0) (2026-11-06)


### ⚠ BREAKING CHANGES

* **cli,mcp:** the removed flags and MCP tools no longer exist.
* **cli:** the removed flags no longer exist.

### Features

* **corpus:** add corpus.py add and remove with per-language templates ([23d849f](https://github.com/casonadams/ripwire-rs/commit/23d849f9cf7c033416f9155b9534c3367c0794bc))
* **corpus:** add measured csharp, php entries (oneof, deepcopy, emailvalidator) ([9d3028a](https://github.com/casonadams/ripwire-rs/commit/9d3028a14083f581ea3874c07788c0dc71a1bb8a))
* **corpus:** bridge language servers to SCIP and cover go, lua, zig, fortran, solidity and bash ([9a81aa8](https://github.com/casonadams/ripwire-rs/commit/9a81aa890175c1cae0613db320966923815e07d4))
* **corpus:** run entries on a native arm64 image via a platform field ([4d7e718](https://github.com/casonadams/ripwire-rs/commit/4d7e71895fd627aa941034b907df81d8aa05bdbf))
* **corpus:** score call resolution against compiler indexes of pinned public repos ([af90f8d](https://github.com/casonadams/ripwire-rs/commit/af90f8dbdc08a753c2039534f3ac8960ace04683))
* **corpus:** swift and gdscript index natively on arm64; both stay blocked ([f602404](https://github.com/casonadams/ripwire-rs/commit/f60240431162950e1fa50182de39fe2215e2c8e8))
* **corpus:** verify scoreboard with a ratcheting baseline, and oracle entries for six more languages ([d2ba068](https://github.com/casonadams/ripwire-rs/commit/d2ba06888d667ef76020401d36b501c55936a55d))
* **cpp:** type C and C++ receivers across files, aliases, smart pointers and specializations ([4a2470f](https://github.com/casonadams/ripwire-rs/commit/4a2470f4661ebea241d8423ad4dda74fb9e96d4e))
* **dart:** type lambda parameters from element-typed call results ([77a09ed](https://github.com/casonadams/ripwire-rs/commit/77a09ed2afedcaf901e52995dfe4565d0687fceb))
* **js:** bind require() and import names to the declaring file ([eee1f5b](https://github.com/casonadams/ripwire-rs/commit/eee1f5bfa86d579ee141d7fa80822df08ede1c17))
* **languages:** type Go, Kotlin, Java, C# and Scala receivers; fix Lua, Zig and Solidity resolution ([f40029c](https://github.com/casonadams/ripwire-rs/commit/f40029c30be2e062eb47380b0eb8cb15e09af1a4))
* **languages:** type receivers in Python, JavaScript, Ruby, Java and Dart ([45830e8](https://github.com/casonadams/ripwire-rs/commit/45830e818a962a35b001539a89660d58b87054c6))
* **resolve,dart,cpp:** resolve chain receivers in the declaring file; Dart mixins and member-only calls ([3fc88a6](https://github.com/casonadams/ripwire-rs/commit/3fc88a698dab92d0ae586b9c27016952bf6ffeae))
* **resolve:** read typed_range occurrences and add --eval-sites; corpus covers kotlin, php, scala and rust ([a9939bb](https://github.com/casonadams/ripwire-rs/commit/a9939bbfb0fa6a0a0e69ac5081311bdb497aef9f))


### Bug Fixes

* **cli,git:** surface unreadable inputs and git read failures ([ab126b3](https://github.com/casonadams/ripwire-rs/commit/ab126b368f2d277db4755a8ebf909dc03704070a))
* **cli:** warn on stderr when crawled files could not be read ([1337835](https://github.com/casonadams/ripwire-rs/commit/13378350ed1ff71f21d54471f00ef9599a168a7c))
* **corpus:** php setup without require-dev; --path mounts the whole checkout ([f0e78ad](https://github.com/casonadams/ripwire-rs/commit/f0e78adfc92c7bf9dce86401834a8546b2e7192c))
* **corpus:** scala template no longer carries scalacheck-only setup ([b77909e](https://github.com/casonadams/ripwire-rs/commit/b77909e0c5d38fefbd7fcf0c98cc1f761e977a99))
* **cpp:** type receivers through alias wrappers and ignore forward declarations ([9fdd958](https://github.com/casonadams/ripwire-rs/commit/9fdd9586ce49c03fa85a13599fee2a1a981b9e6a))
* **dart:** an abstract superclass records its supertypes, so its mixins reach subclasses ([d4c1b55](https://github.com/casonadams/ripwire-rs/commit/d4c1b552ae3c9bbb9f48fef66747ca905e3cd472))
* **dart:** bind cascade sections through the cascade target ([ba6366b](https://github.com/casonadams/ripwire-rs/commit/ba6366bb9c1515414660f6fcd9d0c330d0bc950b))
* **dart:** bodyless class members index as methods ([e439f4a](https://github.com/casonadams/ripwire-rs/commit/e439f4ab6fc8dd5cda3dc63e315b14f852eaa186))
* **edit-check:** exclude a method's receiver from the expected argument count ([4bd0a96](https://github.com/casonadams/ripwire-rs/commit/4bd0a9694b4825531995a2e09d0a42564eb0d018))
* **edit-check:** judge each call by what the resolver binds it to ([7d9bbb2](https://github.com/casonadams/ripwire-rs/commit/7d9bbb20ae491b4962b410751e319cf23cf73bb7))
* **gate,paths:** check class calls against the constructor; Rust test_ modules under src are not tests ([06ecbed](https://github.com/casonadams/ripwire-rs/commit/06ecbedfae6c77a9f7fbd8392ec41d1874312cb9))
* **gate:** count defaulted parameters as optional in edit-check; refresh parity ledger ([e83dd1a](https://github.com/casonadams/ripwire-rs/commit/e83dd1a3a46a3710337eae892e33ed1afee8b53a))
* **ingest:** count crawled files that cannot be read ([5c9ef33](https://github.com/casonadams/ripwire-rs/commit/5c9ef331f2597b893934498b012bbdd24129945c))
* **resolve,rust:** bind module-qualified std-named functions and path calls in macro arguments ([d5f53db](https://github.com/casonadams/ripwire-rs/commit/d5f53dbcddacf9b4e76551971e02d5bea94026f5))
* **resolve:** bind self-only, macro-argument and struct-update calls; raise SCIP floors ([2360707](https://github.com/casonadams/ripwire-rs/commit/23607078f1c6a0ecd082fd1e7fe8b938fb2888a4))
* **resolve:** classify iterator and tree-sitter members as builtin; measure brightscript, cuda, objc, metal ([c65326b](https://github.com/casonadams/ripwire-rs/commit/c65326b0790b2df3f7069c300b6ec2aea8ede733))
* **resolve:** follow Rust re-export facades, glob imports and super paths ([91d3a7f](https://github.com/casonadams/ripwire-rs/commit/91d3a7fb973a2283831ae55a1f11e41c96055612))
* **rust:** decline the prelude drop call instead of leaving it unresolved ([0588ebd](https://github.com/casonadams/ripwire-rs/commit/0588ebd5d59412dc25175195224ff16bad07f67a))


### Performance Improvements

* **cache:** store the auto-cache payload as postcard, not JSON ([1ac58fc](https://github.com/casonadams/ripwire-rs/commit/1ac58fced790cd3955e203b2995382a6069a3f97))
* **clones:** stage Type-3 survivor pairs in parallel with an ordered fold ([f4a5a0d](https://github.com/casonadams/ripwire-rs/commit/f4a5a0deb48e20fa8ca8be42bfcc234f5211ad4b))
* **extract:** walk reference ancestors from the root once ([26b6c60](https://github.com/casonadams/ripwire-rs/commit/26b6c60c44e4f8a27e4482f31b747e756e3ecce4))
* **languages:** read ancestor hooks from one chain per reference ([087a9f5](https://github.com/casonadams/ripwire-rs/commit/087a9f57e2daddadc2a3d94f6bcb03a05589c30b))
* **lint:** scan files in parallel with an ordered fold ([8b999c5](https://github.com/casonadams/ripwire-rs/commit/8b999c5a723939e8bf797ba51c5f1a6dd3c6c9e6))
* **query:** build conceptual BM25 documents in parallel without re-allocating ([26709d2](https://github.com/casonadams/ripwire-rs/commit/26709d24b0f0784609ef324c5797277c815544dd))


### Code Refactoring

* **cli,mcp:** remove dead and alias flags; fold duplicate MCP tools ([e024f7c](https://github.com/casonadams/ripwire-rs/commit/e024f7ce62f45a24516319db331c20833b83b6f0))
* **cli:** cut secondary lens and verb flags and drop layering shims ([8968991](https://github.com/casonadams/ripwire-rs/commit/89689914c73f71ac6b260d618fb53277642c7b99))

## [0.6.9](https://github.com/casonadams/ripwire-rs/compare/v0.6.8...v0.6.9) (2026-11-01)


### Features

* **budget:** 8 KiB default per list, a quarter for secondary lists, size gate in make all ([c103055](https://github.com/casonadams/ripwire-rs/commit/c10305566eb7ebab9aad7c3a167e7dd9a7528fe4))
* **cli:** -h lists only the core Find and Check flags; --help lists all ([bd1c77b](https://github.com/casonadams/ripwire-rs/commit/bd1c77b6aac1540d15cb82924f1e98104bbfaabf))
* **communities:** Leiden from the leiden-rs crate replaces hand-written Louvain ([cc8ac0b](https://github.com/casonadams/ripwire-rs/commit/cc8ac0be4086237c201d45d316dea91c6a40465c))
* **dead-code:** list functions only tests call as &lt;to&gt; rows ([7861578](https://github.com/casonadams/ripwire-rs/commit/786157871ecb350450dad513400bd585384603ea))
* **for:** doc comments, constants and body length shape conceptual ranking ([3778b53](https://github.com/casonadams/ripwire-rs/commit/3778b530319845fbf4e4168f9880d2a8d4125d46))
* **for:** list direct callers on a name-exact answer for one definition ([c7688dc](https://github.com/casonadams/ripwire-rs/commit/c7688dc4bd9ca7abc82119fb3813b263f76baaf3))
* **for:** rank conceptual queries with BM25 from the bm25 crate ([9df598d](https://github.com/casonadams/ripwire-rs/commit/9df598dc44d8fafc97683ad167f64299ba04051a))
* **graphql:** fragments, enum/input/union/scalar types, type references ([2157530](https://github.com/casonadams/ripwire-rs/commit/215753052d668511301f316bdea5374c792a1fdb))
* **impact,ci:** hedged callers are not counted as reach; resolver ceilings in make all ([a14392c](https://github.com/casonadams/ripwire-rs/commit/a14392c93d093bad54c1756d27b86ba745d6d11e))
* **impact:** mark rows first reached by a name-only edge with via=name ([16e1c08](https://github.com/casonadams/ripwire-rs/commit/16e1c087e69b11db8d6dc93e9f4f334c2f00043c))
* **proto:** message and rpc type mentions are edges ([ed3acbd](https://github.com/casonadams/ripwire-rs/commit/ed3acbdbc4452099935da1d4aa3ee9f040c506d2))
* **query:** add --defs verb listing definitions bound by names ([f5fc1ad](https://github.com/casonadams/ripwire-rs/commit/f5fc1adf5743797d9b5318a2ba01cf934054b23b))
* **resolve:** bind a bare call to the file the caller imports ([a42e86d](https://github.com/casonadams/ripwire-rs/commit/a42e86d3711dafed7e5e391c32c846164d2a462c))
* **resolve:** gate on SCIP precision/recall; decline Rust std names count, parent, parse, bytes, peek ([93957a3](https://github.com/casonadams/ripwire-rs/commit/93957a3788e24b07eb51721b88f79ad5535d9b3c))
* **rust:** type receivers through struct fields and free-function return types ([458a4d4](https://github.com/casonadams/ripwire-rs/commit/458a4d41b07a8607311b1f1c826374c5e81314f5))
* **rust:** Type::default() types a binding like Type::new() ([2c12b58](https://github.com/casonadams/ripwire-rs/commit/2c12b58543fe09bba217f5621b05d48105a09a3a))
* **solidity:** new-expressions are calls to the constructed contract ([2c3108a](https://github.com/casonadams/ripwire-rs/commit/2c3108ad4ef8a32c63572d72c42c1b82a0e192dc))
* **sql:** reference the tables a .sql file's statements touch ([4d8181e](https://github.com/casonadams/ripwire-rs/commit/4d8181e6abb7d34a0d5456b5dd645838541464b2))


### Bug Fixes

* **cobol:** PERFORM THRU and GO TO reach their paragraphs ([337faff](https://github.com/casonadams/ripwire-rs/commit/337faff7377a26d04c9467c860688be4afd198c6))
* **dart:** bind C() calls to the class, index named constructors as members ([5d6db3a](https://github.com/casonadams/ripwire-rs/commit/5d6db3a4923e9375cc9e72712e56606bcdca1c33))
* **fortran:** named generic interfaces are definitions ([403da99](https://github.com/casonadams/ripwire-rs/commit/403da99ffdfd1e22d3b5e01f4f36e6b13e7d7445))
* **go:** count method parameters without the receiver list ([6e40ce8](https://github.com/casonadams/ripwire-rs/commit/6e40ce8b7de0e03b54b93b9e4ae7d50a7cc0f1de))
* **hcl:** name labelled blocks by their final label ([ffd7609](https://github.com/casonadams/ripwire-rs/commit/ffd7609ffabf879edfe3a5114d4f983285d5f3bf))
* **java:** record and [@interface](https://github.com/interface) declarations are definitions ([a8e31d0](https://github.com/casonadams/ripwire-rs/commit/a8e31d0f1253f846121efb9dddf23db048127a5f))
* **javascript:** name member-assigned functions by their property ([f412204](https://github.com/casonadams/ripwire-rs/commit/f412204c02048d9ca838102db3c582d728992b5e))
* **kotlin:** typealias declarations are definitions ([1efb8bc](https://github.com/casonadams/ripwire-rs/commit/1efb8bc2719ff0c073695425327e6aff96054f47))
* **languages:** a Rust test_*.rs file outside a test directory is production code ([31a1e01](https://github.com/casonadams/ripwire-rs/commit/31a1e01b6d6267b078631acec006318dbe156783))
* **languages:** C/C++/CUDA/Metal/Zig definition and call-form defects ([6acd1f3](https://github.com/casonadams/ripwire-rs/commit/6acd1f347791f5ac87286ade2ae319d6d4248b60))
* **markdown:** scan links only in prose and name real link targets ([61826fc](https://github.com/casonadams/ripwire-rs/commit/61826fcfe19a02a0092cca1e6c061a6f2a5b2610))
* **objc:** type message-send receivers by their declaration and index class methods ([273745b](https://github.com/casonadams/ripwire-rs/commit/273745ba0991e40cbbbe665b0177e1e1b7893d56))
* **python,erlang:** stop builtin and BIF calls binding to same-named defs; type declared receivers ([c79c032](https://github.com/casonadams/ripwire-rs/commit/c79c0320e3766b97ede191d7edd8abedcf7fc693))
* **quality-delta:** a sidecar baseline no longer calls every callable in a changed file touched ([88f956e](https://github.com/casonadams/ripwire-rs/commit/88f956e54f0b89c3321511dae9ff4f7d2c836ea8))
* **resolve:** a std-named member call needs a receiver proven to be the owner ([1957627](https://github.com/casonadams/ripwire-rs/commit/19576272e74c3e747853a04f1c8cc1d9bc21e6bd))
* **rust:** bind module-qualified type calls through the type segment ([56bbf8e](https://github.com/casonadams/ripwire-rs/commit/56bbf8e26567791b22046fab81193eae921c48e4))
* **scala:** enum definitions and new-expression constructor edges ([83a4256](https://github.com/casonadams/ripwire-rs/commit/83a4256af7a1894acb575d120adfc5f0ae8e6b07))
* **slice:** treat a Rust for-loop pattern as a local binding ([d77ff85](https://github.com/casonadams/ripwire-rs/commit/d77ff856a92d01b05026bce7105e0d4133b255ad))
* **tokens:** price answers from a tokenizer measurement and bound budgets by the whole answer ([e6acb49](https://github.com/casonadams/ripwire-rs/commit/e6acb49d23f74a8ce7ae07e9f58ae1bcf8683e85))


### Performance Improvements

* **for:** build the lego resolution index once (--for 130 ms -&gt; 61 ms warm) ([34abf87](https://github.com/casonadams/ripwire-rs/commit/34abf87f7e661670340568bdaff32771c2a374e6))

## [0.6.8](https://github.com/casonadams/ripwire-rs/compare/v0.6.7...v0.6.8) (2026-10-30)


### Features

* **mcp:** keep the previous root's workspace warm across root switches ([8045902](https://github.com/casonadams/ripwire-rs/commit/8045902b046e2d44b9867baa68724bbcdf7776c6))
* **mcp:** per-call root, index refresh, line seeds, and an honest tool schema ([9258f6b](https://github.com/casonadams/ripwire-rs/commit/9258f6b57b37767bd221e192c6ab279b11d304ce))
* **navigate:** accept @FILE:LINE seeds in the CLI symbol selectors ([5ae6afc](https://github.com/casonadams/ripwire-rs/commit/5ae6afc2024091763d95089e68da84a53aa26148))


### Bug Fixes

* **navigate:** only a FILE:LINE-shaped [@selector](https://github.com/selector) is a seed ([fd5cab5](https://github.com/casonadams/ripwire-rs/commit/fd5cab5d0330ed9963cb75dd23f52b58741b240c))
* **navigate:** seeds work in --safe-delete and --lego; correct the note docs ([48ebde9](https://github.com/casonadams/ripwire-rs/commit/48ebde944ccb6eea2f22eb110fd59583cf429d50))


### Performance Improvements

* **ingest:** keep an ancestor stack while collecting JS/TS and Rust read bindings ([0af032a](https://github.com/casonadams/ripwire-rs/commit/0af032ae2714049379421984b78d41e901de87d1))

## [0.6.7](https://github.com/casonadams/ripwire-rs/compare/v0.6.6...v0.6.7) (2026-10-29)


### Features

* **gate:** actionable PR context and ref-based quality delta ([78c6f9f](https://github.com/casonadams/ripwire-rs/commit/78c6f9fc3cbc19155b8b0a4989d49a06e697c322))
* **resolve:** Python property reads bind to their [@property](https://github.com/property) ([628d66b](https://github.com/casonadams/ripwire-rs/commit/628d66b4dc82617a4f109d40c7600d30c2bab4e2))


### Bug Fixes

* **cli:** --pr-context . names the path when . is no revision ([fccd9e3](https://github.com/casonadams/ripwire-rs/commit/fccd9e3d9dcfceafc8f7d4b33facc8f2b8b4c7fb))
* **gate,rank:** match upstream gating and report dead code accurately ([a400ef2](https://github.com/casonadams/ripwire-rs/commit/a400ef2562492231148c3e588035766328fb6249))
* **gate:** clone groups in the quality delta use the --clones 40-token floor ([f0a7e69](https://github.com/casonadams/ripwire-rs/commit/f0a7e699b0ab911a2be2df653f130d56ffa85658))
* **gate:** dead code exempts only dispatched, registered and protocol methods ([106a87e](https://github.com/casonadams/ripwire-rs/commit/106a87e78903d7cc88867a545d73dd578774ee39))
* **gate:** suppress acknowledged rows and demote idiom collisions, as upstream ([f884ae3](https://github.com/casonadams/ripwire-rs/commit/f884ae3d7c07a6a6ccc781c061be70a602d49e66))
* **resolve:** a path-qualified call binds to the type its last segment names ([a4a7cae](https://github.com/casonadams/ripwire-rs/commit/a4a7caeb7a29bb5ba393abd2b4324a1efafff26c))
* **resolve:** bare calls never reach class members in Python, TypeScript and JavaScript ([2f49f08](https://github.com/casonadams/ripwire-rs/commit/2f49f08833b85587d2499152161dbd702a99de9f))
* **resolve:** Python methods named like container methods need their type on an unknown receiver ([44ccc7b](https://github.com/casonadams/ripwire-rs/commit/44ccc7b030c109072534842db484e81032b9cc2d))
* **serialize:** row_bytes measures rows as the minified output emits them ([4fa594b](https://github.com/casonadams/ripwire-rs/commit/4fa594b652dd6497de01c67cff5cbf8b6c9d68e2))


### Performance Improvements

* **cache:** key the analysis cache on crawler options ([c1f0465](https://github.com/casonadams/ripwire-rs/commit/c1f0465071769c0ac9ec24abf46d60a39760d31f))
* **clones:** the quality delta compares only pairs that touch a changed body ([280d520](https://github.com/casonadams/ripwire-rs/commit/280d520fef61d9df0e7197613b5205d96f534ea5))

## [0.6.6](https://github.com/casonadams/ripwire-rs/compare/v0.6.5...v0.6.6) (2026-10-27)


### Features

* **eval:** score call resolution against a SCIP index ([ec06c9b](https://github.com/casonadams/ripwire-rs/commit/ec06c9bbca607ca617487b9e528f8a7b1bda74fd))
* **export:** write the call graph as GraphML or node-link JSON ([216de7a](https://github.com/casonadams/ripwire-rs/commit/216de7a6429700479f6ba3c31506ed9f76f590b1))
* **mcp:** server instructions and the call shapes agents write ([ec7c3d9](https://github.com/casonadams/ripwire-rs/commit/ec7c3d97b2685e6491e2c18063c958a8769c87d7))
* **resolve:** typed method dispatch and per-language resolution fixes ([59f0dde](https://github.com/casonadams/ripwire-rs/commit/59f0dde67275f096e7d50a62f2cda0929e30d830))


### Bug Fixes

* **cli:** make --index-out write the index cache ([a1e25b9](https://github.com/casonadams/ripwire-rs/commit/a1e25b9271e6bc92af56e68a111729dbb6c12ee6))


### Performance Improvements

* **resolve:** cut import-resolution and scan costs ([dd4bbc7](https://github.com/casonadams/ripwire-rs/commit/dd4bbc787f6edc4f7306dfcf10014c321e4bdef9))

## [0.6.5](https://github.com/casonadams/ripwire-rs/compare/v0.6.4...v0.6.5) (2026-10-23)


### Features

* **sql,mcp:** index Dataform .sqlx models; scope MCP tools by path ([8496aac](https://github.com/casonadams/ripwire-rs/commit/8496aac485cca7eb8e5a2803525cf0a668f37195))


### Bug Fixes

* **ci:** install the release target for the pinned toolchain; force the cccc install ([0cd4d9b](https://github.com/casonadams/ripwire-rs/commit/0cd4d9b97754ba07030fce4c11272dffc0999c47))
* **resolve,mcp,lanes,sql:** close DIRT audit issues 1-4 ([64e53bc](https://github.com/casonadams/ripwire-rs/commit/64e53bcf5c8fada06a0e8d09994c2c6780f276e9))

## [0.6.4](https://github.com/casonadams/ripwire-rs/compare/v0.6.3...v0.6.4) (2026-10-23)


### Features

* **merge-scout:** compute arms from git; fix parity on pull-request checkouts ([5b0996a](https://github.com/casonadams/ripwire-rs/commit/5b0996aab7e2a7ce975d8132e4730714616e7ca1))
* **navigate:** group declarations and report template and macro provenance ([d511a75](https://github.com/casonadams/ripwire-rs/commit/d511a754cf7e123598ad8a653379eece99e95eb9))
* **output:** derive default row caps from the output budget ([593e427](https://github.com/casonadams/ripwire-rs/commit/593e427b54a6f93cb1cf0efc2283f884ee52cbd0))
* **output:** derive pack-task, recall, for and report sizes from the token budget ([df5b104](https://github.com/casonadams/ripwire-rs/commit/df5b1046b1b67a9cb157403414774136f6672b45))
* **parity:** generic paged-list rule and counted defect ledger ([e28e206](https://github.com/casonadams/ripwire-rs/commit/e28e206712e282227f75ac48443eedf95618b8f2))
* **quality-delta:** pair renamed functions so a rename cannot hide a regression ([7da4bad](https://github.com/casonadams/ripwire-rs/commit/7da4bad3dbbd0afb5e7cecf2c3e85cf1002142b9))
* **resolve:** bind pybind11 exports and overlay SCIP indexes ([7fd237f](https://github.com/casonadams/ripwire-rs/commit/7fd237f701aa090f0647a756428af3185fef2bf8))
* **retrieval:** admit and rank coordinating implementations for conceptual queries ([9fc1083](https://github.com/casonadams/ripwire-rs/commit/9fc1083a326f0adf3031beff3444f44db2b68e24))
* **typescript:** derive assertion-script run commands; show humps and deep in panel evidence ([c21608c](https://github.com/casonadams/ripwire-rs/commit/c21608cbee9d9244d4ce3152eb9a980c8905519a))
* **typescript:** factory return inference, contract members, class-field receivers ([6dc638b](https://github.com/casonadams/ripwire-rs/commit/6dc638b2241206913d9165bb4f6054fe6ffaddb8))


### Bug Fixes

* **cache:** include uncommitted working-tree state in the cache key ([0dcdacd](https://github.com/casonadams/ripwire-rs/commit/0dcdacd5eb51ca7cc5de80e6400e56310fb28949))
* **cli:** --hotspots and --clones honor --limit/--offset; close command plugin boundary gaps ([4fee867](https://github.com/casonadams/ripwire-rs/commit/4fee867affd896575eb46063ed1e1ab7c2a06ae8))
* **cli:** --nonlocal-state honors --limit/--offset ([01ad942](https://github.com/casonadams/ripwire-rs/commit/01ad94222b1a62d28bfa8d3439ed33287727e475))
* **cli:** honor load options in --html and drop dead nav serializers ([6fd7dc2](https://github.com/casonadams/ripwire-rs/commit/6fd7dc2c247c00fb5f667ebc49dad2fa284d5dd0))
* **cli:** root help shows the command about text ([22ca6fc](https://github.com/casonadams/ripwire-rs/commit/22ca6fc0bc5ad6e89140a4249f2aa321525df793))
* **crawler:** index a single file passed as the root ([5421a0c](https://github.com/casonadams/ripwire-rs/commit/5421a0ca0b9e5e3c0e1c3a2ec3d795b3d498d617))
* **dead-code:** count Rust identifier uses before reporting internal functions ([b99af42](https://github.com/casonadams/ripwire-rs/commit/b99af42eaa17e2c20cdfca3ff99a953ced9dfde4))
* **dead-code:** give Rust free functions internal linkage ([089537b](https://github.com/casonadams/ripwire-rs/commit/089537b9e572971c25b9b60472a35961f0f965e5))
* **gate:** compute safe-delete, seams, edit-check and macro-call facts instead of constants ([4137e96](https://github.com/casonadams/ripwire-rs/commit/4137e96e08bb7e30da4ab3db16a662898601ded0))
* **gate:** partner tests follow upstream rules ([3f17967](https://github.com/casonadams/ripwire-rs/commit/3f1796701f35f15251d081a0ff1f52a8ea51de2b))
* **grep:** count read hits only within the symbol's dialect group ([1ac821d](https://github.com/casonadams/ripwire-rs/commit/1ac821d290c3818621765b6cd7c6f87154710c1b))
* **handoff,plan-lanes,flip:** replace invented values with measurements ([e194a28](https://github.com/casonadams/ripwire-rs/commit/e194a2866f020f71b79b98e9c394a8e859e80f0b))
* **metrics:** measure biggest-first and comment coherence from source; report every churned callable ([2370c85](https://github.com/casonadams/ripwire-rs/commit/2370c85f714ce032f801ea55cb10f068f31f4764))
* **nonlocal-state:** Rust const and non-mut static are not mutable cells ([4c841c8](https://github.com/casonadams/ripwire-rs/commit/4c841c8fac60594fbddb79c971b3e1dc96fbca7c))
* **pack-task:** seed test candidates from ranked symbols, not whole files ([92ab05d](https://github.com/casonadams/ripwire-rs/commit/92ab05db7ef08556fe5d1a01c99055f3b7cbaa9e))
* **panel:** label the state lens and derive the historical cut from corpus churn ([287024a](https://github.com/casonadams/ripwire-rs/commit/287024a99928c4f7c142fefe24124bc2774b769b))
* **parity:** clear fifteen defect entries and tighten the parity checker ([757cedf](https://github.com/casonadams/ripwire-rs/commit/757cedfd3f868acd883a30150aef2d250760b501))
* **parity:** make the upstream timeout configurable and say when a command was not compared ([f16942d](https://github.com/casonadams/ripwire-rs/commit/f16942d34a8081e047da08318705994f76e2e172))
* **parity:** validate situ XML contract ([be861dc](https://github.com/casonadams/ripwire-rs/commit/be861dcdc2ea38453894fe803e30e23b252826c6))
* **pr-context,whereis,doctor:** honor the base ref and stop stamping HEAD outside git ([8558cea](https://github.com/casonadams/ripwire-rs/commit/8558cea701d565dbf30ce08107fc0349cfccb26d))
* **quality-panel:** back historical with git churn and add lexical and per-finding evidence ([e707825](https://github.com/casonadams/ripwire-rs/commit/e707825905a0ce06aab1c9cc5c2ced6a17d3becf))
* **resolve:** disclose declined calls, edge provenance, and per-language complexity ([139f27c](https://github.com/casonadams/ripwire-rs/commit/139f27cc41653615a8414d162898381c28661191))
* **rust:** drop unconfirmed macro-argument calls; keep the doctor legend valid XML ([de93317](https://github.com/casonadams/ripwire-rs/commit/de9331786bfb089d1d44931d93a01faf64d75fe8))
* **scan-skills:** flag credential path references (~/.ssh, ~/.aws) ([c919787](https://github.com/casonadams/ripwire-rs/commit/c919787546b6567fbdb6ba66644136a47e2ae5a1))
* **signature:** parser-bounded headers keep object-literal return types ([7e298f9](https://github.com/casonadams/ripwire-rs/commit/7e298f98a100cdc18836324e25228f15c2daa751))
* **state:** report constants as state only when the corpus mutates them ([b2fdae7](https://github.com/casonadams/ripwire-rs/commit/b2fdae79b3bfb5b5c176a14fdbdf8ed55d6591fe))
* **typescript:** a fluent builder's body is its handler callback ([0dd22a8](https://github.com/casonadams/ripwire-rs/commit/0dd22a8f47c69aa823b1bac7d0109bceed9dad56))
* **typescript:** chained factory builders define module functions ([274a27e](https://github.com/casonadams/ripwire-rs/commit/274a27e608c185dc7c8b3623c1b008dedcf3025d))
* **typescript:** definition spans keep export and JSDoc; exact-name lookups serve the body ([5439911](https://github.com/casonadams/ripwire-rs/commit/5439911ee0791d946dd6bc60f88a3731af46a3c8))
* **typescript:** fluent handler consts are functions; multi-line return signatures ([f9e07d8](https://github.com/casonadams/ripwire-rs/commit/f9e07d84d9fb96ac49f1202e108d764ea650c003))
* **typescript:** immutable scalar consts are not mutable state ([64269c8](https://github.com/casonadams/ripwire-rs/commit/64269c816138845388be49c2dbc68c3acd183f86))
* **typescript:** interface calls reach structurally conforming classes ([137e9fa](https://github.com/casonadams/ripwire-rs/commit/137e9fa4dd814dfecd66f5a37114b1fe58e35771))
* **typescript:** nested-callback callers, no name binding to non-callables, lexical state scope, .check.ts partners ([32072f4](https://github.com/casonadams/ripwire-rs/commit/32072f428230e7538e6ea6497318b53985b469da))
* **typescript:** typed receivers dispatch through declared implementations ([668dc54](https://github.com/casonadams/ripwire-rs/commit/668dc546a495a801a0b4a659da482525ae613e70))
* **uses:** report Rust scoped call sites as calls, not reads ([873c8e1](https://github.com/casonadams/ripwire-rs/commit/873c8e12bf1d448d8995d3bfbe49846476f639b0))

## [0.6.3](https://github.com/casonadams/ripwire-rs/compare/v0.6.2...v0.6.3) (2026-10-21)


### Bug Fixes

* **build:** use tree-sitter-fortran crate and patch COBOL scanner for MSVC ([1483ee2](https://github.com/casonadams/ripwire-rs/commit/1483ee2559cd00ed5fdf30fdaacd9603656986a9))

## [0.6.2](https://github.com/casonadams/ripwire-rs/compare/v0.6.1...v0.6.2) (2026-10-21)


### Features

* **affected:** add partner-named tests to --affected and --test-gate ([692f637](https://github.com/casonadams/ripwire-rs/commit/692f63789bd9c856ae4ef87414acddb85a2b815e))
* **cli:** accept remote git URLs as the root ([5a46c5e](https://github.com/casonadams/ripwire-rs/commit/5a46c5e9bb2fc684602573ace6d3a78c3ce4aa5f))
* **cli:** add rw binary shorthand alongside ripwire-rs ([f94ff93](https://github.com/casonadams/ripwire-rs/commit/f94ff9394d7209b1e65d2f511719ec48c59ff004))
* **gate:** real --test-gate report, test runners, language hooks ([1a8effd](https://github.com/casonadams/ripwire-rs/commit/1a8effd12e13c752467101a5a47b408adf0b6974))
* **languages:** add BrightScript, Fortran, and COBOL support (39 languages) ([b808cbc](https://github.com/casonadams/ripwire-rs/commit/b808cbcaeacba2cc9a61a45971d16a7f301df208))
* **languages:** resolve TS/JS imports through tsconfig paths aliases ([c2ba34e](https://github.com/casonadams/ripwire-rs/commit/c2ba34ed60fcef07ef29ae08c803e3d9c582ea49))


### Bug Fixes

* **ci:** handle shallow history in coverage and doctor parity on CI ([918c5b6](https://github.com/casonadams/ripwire-rs/commit/918c5b6b48f65aa1e02299fc11d791dc961f2578)), closes [#17](https://github.com/casonadams/ripwire-rs/issues/17)
* close --at, --tree, --whereis and --test-gate parity gaps ([0a8efd1](https://github.com/casonadams/ripwire-rs/commit/0a8efd1af7bfe036eb7882f51d6f59267f9778d4))
* **crawler:** index dot paths like upstream; skip generated files ([b9e69f9](https://github.com/casonadams/ripwire-rs/commit/b9e69f9dde22f63e2091949bd356a9c8529d33d6))
* **doctor:** report total supported languages (39) in tree-sitter check ([a15fccf](https://github.com/casonadams/ripwire-rs/commit/a15fccf66dc805c61b836fe143062ae315f0820b))
* **doctor:** run nine real setup checks instead of a hardcoded pass ([c27c4ae](https://github.com/casonadams/ripwire-rs/commit/c27c4ae446472d16e26411ea719159087c526e8c))
* **edit-check:** emit every caller row and honor --limit/--offset ([4afaecb](https://github.com/casonadams/ripwire-rs/commit/4afaecba2df935e61be829f4c88334176f8b344d))
* **flags,mentions:** scan CI workflows; read docs by language ([2e4848a](https://github.com/casonadams/ripwire-rs/commit/2e4848ac4a9738d1af2049466f7a41f40a6a9ad9))
* **flags:** match upstream env-read and settings-gate extraction ([960f8e3](https://github.com/casonadams/ripwire-rs/commit/960f8e31db4ae0c015acaccc6f2140d4265f94f0))
* **git:** run every git subprocess with core.fsmonitor=false ([8ed9535](https://github.com/casonadams/ripwire-rs/commit/8ed9535eb38ff0a7d3fd29d2e9668a8a09fe94d6))
* **impact:** list only real import edges as importers ([acfa3cf](https://github.com/casonadams/ripwire-rs/commit/acfa3cf00e808786243cf163ce8e1fe91e4436ae))
* **ingest:** attribute top-level references to a per-file &lt;file-scope&gt; owner ([b775ad0](https://github.com/casonadams/ripwire-rs/commit/b775ad00d59c90f40b8e2d9881d59b70150496f8))
* **ingest:** calls through a parameter never bind to a global ([84cc5c7](https://github.com/casonadams/ripwire-rs/commit/84cc5c7b009655539825419d9a598b6b1bca13c8))
* **ingest:** qualify calls through lowercase module aliases ([0bcc8fc](https://github.com/casonadams/ripwire-rs/commit/0bcc8fc004851d4730806007fa836b04274d987f))
* **navigate:** page --callers/--callees; honest --grep enclosing rows ([27987b9](https://github.com/casonadams/ripwire-rs/commit/27987b9b93f50d318f29d6edb36c3be5c618075f))
* **parity:** close navigation, search, and lint gaps ([e127ab8](https://github.com/casonadams/ripwire-rs/commit/e127ab84b7a0267130dbe2b1a8a0f6e1db5aaa77))
* **recall:** serve BM25-ranked markdown sections under a token budget ([e96871e](https://github.com/casonadams/ripwire-rs/commit/e96871e52504f5101171b14743fbab228af6da5f))
* **recall:** stop 4-line title preambles outranking full sections ([c1e189c](https://github.com/casonadams/ripwire-rs/commit/c1e189c23ff416991e7850bbbd9de77b5da3dd25))
* **release,docs:** restore RPM spec heredoc EOF and use DNF5-compatible repo setup ([27c0bc0](https://github.com/casonadams/ripwire-rs/commit/27c0bc0603b63cf7cdb0e3a1053b07d73a6e1ef7))
* **resolve:** bind embedded SQL to tables only; resolve Python module aliases ([f22d010](https://github.com/casonadams/ripwire-rs/commit/f22d0108ae33ea8cbf271e47807aea37d99d6f39))
* **scripts:** use main branch for tree-sitter-brightscript in update-grammars ([5f19119](https://github.com/casonadams/ripwire-rs/commit/5f191193b36d531c5c20bb3231494015a4342033))

## [0.6.1](https://github.com/casonadams/ripwire-rs/compare/v0.6.0...v0.6.1) (2026-10-19)


### Features

* **orchestration:** port multi-agent orchestration algorithms and add 7th workflow ([eba7def](https://github.com/casonadams/ripwire-rs/commit/eba7def8b5f57e956efe8a1530b07922fa762cf1))


### Bug Fixes

* **gate:** cover load_revision_baseline_incremental on clean worktree and reduce CRAP ([8ff8fb5](https://github.com/casonadams/ripwire-rs/commit/8ff8fb54e969e21c0abf76805d0cde4a2f149e94))

## [0.6.0](https://github.com/casonadams/ripwire-rs/compare/v0.5.5...v0.6.0) (2026-10-19)


### Features

* **dist,docs:** add APT/RPM release packaging, docs/INSTALL.md, and update www pages ([89c1aa5](https://github.com/casonadams/ripwire-rs/commit/89c1aa5e598d285649e0e5ef017b3a32720f59c2))


### Documentation

* **readme,agents:** align design principles and 6 core workflows ([1f25aae](https://github.com/casonadams/ripwire-rs/commit/1f25aae25a20377a3130562560fbe8681fba8fef))

## [0.5.5](https://github.com/casonadams/ripwire-rs/compare/v0.5.4...v0.5.5) (2026-10-19)


### Features

* **cli,parity:** add --stable, body compression, notebook recall, and skill injection rules ([84599d7](https://github.com/casonadams/ripwire-rs/commit/84599d7d1309f07f05144427e399685b00ec1d01))
* **ingest:** enforce tags.scm capture gates and ripwire-rs protocol naming ([fa24420](https://github.com/casonadams/ripwire-rs/commit/fa244203ad5028d35721d7fa985242089234c41f))
* **languages:** split into per-language trait modules and add 5-layer graph protocol suite ([f635e4c](https://github.com/casonadams/ripwire-rs/commit/f635e4cc7d00cb4dfe830fcb07c3b5055373e186))


### Bug Fixes

* **parity:** allow count-dependent rows_next fold attribute in validate-parity ([c5f458e](https://github.com/casonadams/ripwire-rs/commit/c5f458e9879e73b849b28d3bb2223bf9d3da3614))

## [0.5.4](https://github.com/casonadams/ripwire-rs/compare/v0.5.3...v0.5.4) (2026-10-18)


### Features

* **analysis:** close parity gaps in slicing, C++ extraction, pagination, and map ranking ([64a2639](https://github.com/casonadams/ripwire-rs/commit/64a2639c4d7f2d0a7af25fae4e208ac75ec1e657))
* **analysis:** unify corpus traits and improve cross-repo graph accuracy ([48c254c](https://github.com/casonadams/ripwire-rs/commit/48c254c2ff15a3ca9495cfb501003cabd7065840))
* **deps:** resolve Rust mod edges and super paths, and unify Flags/StrayContent/Mentions onto XmlReport ([e6f8f1b](https://github.com/casonadams/ripwire-rs/commit/e6f8f1b5b0e14ef7fbb60412f5498457641db978))
* **graph:** resolve polymorphic trait calls, trace file:line frames, and paginate match hits ([f8b2cbd](https://github.com/casonadams/ripwire-rs/commit/f8b2cbdabbc32499dc2551e847bc440201f82490))
* **ingest,navigate,gate:** improve knowledge precision and trait ergonomics across lenses ([a175fb9](https://github.com/casonadams/ripwire-rs/commit/a175fb9efbb8ee80f6d6d91c5594a8ce1b27d918))
* **languages:** tighten multi-language stdlib qualifiers and Dart AST extraction ([06ec114](https://github.com/casonadams/ripwire-rs/commit/06ec114ab60632d2a932f5b044e1023f98ed0757))
* **navigate:** close parity gaps on impact importers, doc-drift, C++ uses, and task budgets ([2946c5e](https://github.com/casonadams/ripwire-rs/commit/2946c5eca5094082fd9104c6f3f5a43611113de9))
* **navigate:** support qualified uses, lego method contracts, and generic workspace imports ([da8a0ed](https://github.com/casonadams/ripwire-rs/commit/da8a0ed3b2136a35fd4fe5c5ac783e662458601f))
* **resolve:** add ResolutionLookup trait, C-family macro blanking, and std-member gates ([e1b70d8](https://github.com/casonadams/ripwire-rs/commit/e1b70d8eb51a4ed643e9533af8bab58db51a4c89))
* **resolve:** tighten std/builtin call binding, entry filtering, and task ranking ([8541007](https://github.com/casonadams/ripwire-rs/commit/854100722e4e3f22c9b1916d4e103170a3f6d240))
* **resolve:** triage unresolved calls, extract C++ attribute methods, and refine doc-drift ([1ba9d00](https://github.com/casonadams/ripwire-rs/commit/1ba9d008f1a88dc5d6981d14241c7d78b636dfea))
* **retrieval,slice,resolve:** close parity gaps in signature spans, task lens, slice context, and disambiguation ([b45ca9c](https://github.com/casonadams/ripwire-rs/commit/b45ca9c5c57da61ff3f35b09a6b94067103a8743))
* **serialize:** add PathLayerExt and GitStampExt traits, layer() query filter, and exemplar callee signatures ([74c1fe8](https://github.com/casonadams/ripwire-rs/commit/74c1fe881989f690a07e86701b1e97a4fcca5b4f))
* **serialize:** add PathLayerExt::write_layer_attr, stream XML serializers, and report files_unlisted in --tree ([9cb62e6](https://github.com/casonadams/ripwire-rs/commit/9cb62e692e38265d4b9a5c2ce880949aeb514e78))
* **serialize:** close cross-repo XML parity and knowledge gaps via report traits ([ef012ff](https://github.com/casonadams/ripwire-rs/commit/ef012ffba24b67472951cd0b6b39d916a887f2a7))


### Bug Fixes

* **handoff,retrieval,metrics:** emit detached HEAD attribute and improve cross-repo lens precision ([55d4207](https://github.com/casonadams/ripwire-rs/commit/55d4207c2b54529eb009032d105e1419c822613d))


### Performance Improvements

* **metrics:** make hotspot symbol aggregation O(F+S) and simplify CorpusView lookups ([16ce361](https://github.com/casonadams/ripwire-rs/commit/16ce361fee5d0c38e3b5e69ca2f396bb0c628336))

## [0.5.3](https://github.com/casonadams/ripwire-rs/compare/v0.5.2...v0.5.3) (2026-10-17)


### Features

* **languages,lint,navigate,serialize:** filter C++ cast keywords, refine C-family lint precision, prune impact mega-hubs, and expand XmlReport ([dafb6fc](https://github.com/casonadams/ripwire-rs/commit/dafb6fceb3e1b45f7c46bbf1d9d5be39712a877a))
* **lint:** back every catalog rule with a FileLintRule or SymbolLintRule trait impl ([cb0c5a5](https://github.com/casonadams/ripwire-rs/commit/cb0c5a593442cb1e8ffc29a56108d8eb43f04a72))
* **serialize,graph:** extend XmlReport with graph_gauges/pr_iters and compute real resolver gauges ([f18e1e8](https://github.com/casonadams/ripwire-rs/commit/f18e1e8e21576974cb27d7cd7e84e3eecad2860b))


### Bug Fixes

* **ci,crap,parity:** enforce zero-warning make all/crap and v0.6.7 clean-tree parity ([4c8a875](https://github.com/casonadams/ripwire-rs/commit/4c8a875058b85e6e8e5f6ab6b01bd9804e1a77e2))
* **lint,quality-delta:** mask comments and literals before pattern checks ([16b9c5d](https://github.com/casonadams/ripwire-rs/commit/16b9c5d1a85e8a00575591635c1bd3cea0c86014))

## [0.5.2](https://github.com/casonadams/ripwire-rs/compare/v0.5.1...v0.5.2) (2026-10-16)


### Features

* **cli,gate,lint:** wire all CLI filter/scope/ack flags, 12 delta kinds, and 39 lint rules ([aeab792](https://github.com/casonadams/ripwire-rs/commit/aeab7921560e47438bfde07bb8aa2d075031ed4f))
* **flags,mcp:** scan all code files with root-relative paths in --flags and lazy-load MCP git history ([ec406bb](https://github.com/casonadams/ripwire-rs/commit/ec406bb524395533cc89288e47deefaa057a49ba))
* **metrics,doc-drift,navigate:** compute field-affinity, graph_ambiguous, and .scm doc-drift corroboration ([ccc44bb](https://github.com/casonadams/ripwire-rs/commit/ccc44bbd1f1057376f5e08e47316d01d64f3004a))
* **metrics,gate,navigate:** compute real values for comment-coherence, context-ratio, handoff, pr-context, grep, and impact ([4c67673](https://github.com/casonadams/ripwire-rs/commit/4c67673f95e4d3ea6a0e8986e42b3f274d87125c))
* **metrics,retrieval:** add body-reference corroboration for --for and C/C++ ConfusionFamily in --quality-panel ([f73bb48](https://github.com/casonadams/ripwire-rs/commit/f73bb4866bb6fa699ba2e4eb50168e26519da594))
* **retrieval:** improve --for multi-term ranking and invalidate stale cache on version bump ([42e51e3](https://github.com/casonadams/ripwire-rs/commit/42e51e3882d0bd7e6b52706c61ad3ac07857f55d))
* **validate,skills:** add computed-metric invariants, validate-knowledge suite, and repo-local parity skill ([113a522](https://github.com/casonadams/ripwire-rs/commit/113a522483d9da8ec5c310b4c64aec8177ba0280))


### Bug Fixes

* **cli,mcp:** propagate root path in notes, pr-context, and MCP slice ([9d4e62c](https://github.com/casonadams/ripwire-rs/commit/9d4e62cedd827a6f944203bf7da8d6e20b0640f0))
* **crawl:** apply --ignore-tests and --max-file-size at crawl time ([264aba7](https://github.com/casonadams/ripwire-rs/commit/264aba786cb22e790fcb8a4d255b15d5b00b9461))
* **for:** implement --sections and the counted &lt;lego&gt; stub ([abf9265](https://github.com/casonadams/ripwire-rs/commit/abf926532a177821d0e5698f91757f96ca4f457f))
* **metrics:** resolve root-relative file paths in comment-coherence and quality-panel ([4c14c16](https://github.com/casonadams/ripwire-rs/commit/4c14c16d336e75d859e55f27dec4cc485ec5000b))
* **quality-ack:** write real content ids instead of a zero cid ([2b0e261](https://github.com/casonadams/ripwire-rs/commit/2b0e261a0773bc68c03132b16ec562adcd18966d))
* **quality-baseline:** refuse dirty pins unless --allow-dirty ([04d9cf6](https://github.com/casonadams/ripwire-rs/commit/04d9cf6f11084d354d7cb6ef0213cb847e81e04e))
* **quality-baseline:** stamp the real HEAD sha ([3987528](https://github.com/casonadams/ripwire-rs/commit/39875282ad11ad009d16e58648373e8352ca3eae))
* **quality-delta:** honor --show-stale by collapsing stale-ack rows ([174ce2f](https://github.com/casonadams/ripwire-rs/commit/174ce2fbf9f84c9c0c77ee47a91d853a4ee4ac2a))
* **quality-delta:** report each regression's real symbol line ([5a4f628](https://github.com/casonadams/ripwire-rs/commit/5a4f628eed7846b9474a204ed47142f157167060))
* **zoom:** compute a real multi-level Louvain hierarchy ([3256065](https://github.com/casonadams/ripwire-rs/commit/32560650ca757d6b50dcc7b70d9b3a757ca6a9de))


### Performance Improvements

* **grep:** index symbols by file and caller counts in call_grep_with_context ([08656ad](https://github.com/casonadams/ripwire-rs/commit/08656ad249c40bcc04f236d709cc99b89b32cfee))

## [0.5.1](https://github.com/casonadams/ripwire-rs/compare/v0.5.0...v0.5.1) (2026-10-15)


### Features

* **doc-drift:** wire probe_name_history into --doc-drift --with-history ([8488dfd](https://github.com/casonadams/ripwire-rs/commit/8488dfd831278b5502a28f131bbb4615d1730918))
* **parity,legend:** achieve 67/67 DOM parity, add legend encyclopedia/dedup, and wire CLI knobs ([be38243](https://github.com/casonadams/ripwire-rs/commit/be38243411f0ed602326c6e4c1bd7da903891e45))


### Bug Fixes

* **contract,resolve:** ignore non-definition query matches in edit-check and resolve single-file Tier 3 candidates ([e341dd6](https://github.com/casonadams/ripwire-rs/commit/e341dd60c68d4510b64c8e26a02d06a0df084aa1))
* **dart,navigate:** resolve private method edit-check visibility, named param arity, and multi-def caller union ([cf3e769](https://github.com/casonadams/ripwire-rs/commit/cf3e769bf066865b12863a82984aa335472a0d37))
* **parity:** resolve DIRT.md discrepancies and unify language semantics behind trait ([8bf58c8](https://github.com/casonadams/ripwire-rs/commit/8bf58c88f0ee6cfc8b97be2325878a434fa92240))

## [0.5.0](https://github.com/casonadams/ripwire-rs/compare/v0.4.1...v0.5.0) (2026-10-14)


### Features

* **arch:** implement --arch layering rules, --mermaid diagrams, and --zoom ([eebcb78](https://github.com/casonadams/ripwire-rs/commit/eebcb783df86083847117b53756e46a284e11fb4))
* **bench:** add cargo bench pipeline suite and Makefile bench targets ([6456639](https://github.com/casonadams/ripwire-rs/commit/64566396814fbc573d4c07b695eb1bd9adfa75d7))
* **bench:** add performance and resource benchmark target to Makefile ([d3afaf3](https://github.com/casonadams/ripwire-rs/commit/d3afaf3791591d07d51c8eb12f84631102ac24bc))
* **cli:** add top-k, schema legend, test layering, and git-HEAD delta parity ([9d6368a](https://github.com/casonadams/ripwire-rs/commit/9d6368abd8f7c6b01048e4c9d5ac2714adb7ebb7))
* **cli:** complete 1-to-1 feature and flag parity with ripwire engine ([3b44f34](https://github.com/casonadams/ripwire-rs/commit/3b44f348e71d529c343bc13d102c59319e41fbe4))
* **cli:** complete 1:1 parity with CLI mutations, session tools, and advanced queries ([9f3907c](https://github.com/casonadams/ripwire-rs/commit/9f3907c02ac268201bad19fcbfa74b32792d697f))
* **cli:** expose all top-level Ripwire workflow flags and XML query serializers ([dce2f10](https://github.com/casonadams/ripwire-rs/commit/dce2f105e8c2ec36ab7c1c196d231ebf9c83fec5))
* **cli:** implement categorized clap CLI and core MCP stdio server ([f40da01](https://github.com/casonadams/ripwire-rs/commit/f40da015e1ac1ef7e7b08a39ea6f88d5b8cc6e2f))
* **cli:** implement SARIF export, cochange-groups, transactional edit-plan, global --json, --lsp, and arch globs ([b55bffe](https://github.com/casonadams/ripwire-rs/commit/b55bffea8db1715871e36253a791685cae4e2a27))
* **clones:** implement AST clone detector with Type-1/2/3 matching and idiom demotion ([cf47f85](https://github.com/casonadams/ripwire-rs/commit/cf47f85e908dc1889f2f02d0445118169e902404))
* **distribution:** rename crate to ripwire and binary to rw ([a840f28](https://github.com/casonadams/ripwire-rs/commit/a840f2818da638e1007324c1ae00ce2ffead08c6))
* **domain:** implement SoA model and thread-safe string interner ([42ee6cf](https://github.com/casonadams/ripwire-rs/commit/42ee6cfd59cc8aca67da2e135dafe9a7ab5f73b1))
* **gate:** implement --map-diff, --seams, --pr-context, and --merge-scout ([396d729](https://github.com/casonadams/ripwire-rs/commit/396d729967fdf9187be81b6a7845d27fc2ca342d))
* **gate:** implement pre-commit contract checker and affected test reachability mapper ([f28d1d1](https://github.com/casonadams/ripwire-rs/commit/f28d1d1e7264dffcd6ed02eb749dc1102af71cda))
* **gate:** implement quality delta pre-commit gate and baseline snapshotting ([2744531](https://github.com/casonadams/ripwire-rs/commit/274453162aa0823e68865b69adc6ff0c28ebc562))
* **gate:** implement short-horizon-churn, nesting, params, quality acks, and exit code 2 contract ([2c9db2f](https://github.com/casonadams/ripwire-rs/commit/2c9db2f4f1ce31499c7fd182c9b9bb08a26339a6))
* **git:** implement git commit history mining and shotgun surgery co-change detector ([815f95c](https://github.com/casonadams/ripwire-rs/commit/815f95cf96c300e9ff3b89fc8bb4c3ae5e58a7b8))
* **grammars:** add HTML and CSS tree-sitter grammars ([b7f1392](https://github.com/casonadams/ripwire-rs/commit/b7f1392dc20d19c2874c92dc58f79f09f8289601))
* **grammars:** add Scala and Erlang tree-sitter grammars ([2fe8403](https://github.com/casonadams/ripwire-rs/commit/2fe84035e677eb6fd5a8f4215fcab4c1c3e041a9))
* **grammars:** add SQL, Protobuf, GraphQL, and Dockerfile support, expanding to 35 languages ([c951c9a](https://github.com/casonadams/ripwire-rs/commit/c951c9a6681da097940b5d0a3e4bff76cb3dc617))
* **grammars:** add Zig, Solidity, and HCL tree-sitter grammars ([5020560](https://github.com/casonadams/ripwire-rs/commit/50205606f7f8f885aa5f942f5afc9b2504376010))
* **grammars:** expand language support to 31 languages across systems, cloud, functional, and web ([224fe31](https://github.com/casonadams/ripwire-rs/commit/224fe3106447c9a0ad5d212eb763affc8659c2ad))
* **graph:** implement reference resolution ladder and in-edge CSR construction ([aa9317f](https://github.com/casonadams/ripwire-rs/commit/aa9317f883d2dbdad5ce7142eef57893f8ef8972))
* **ingest:** add Objective-C and Objective-C++ support ([be0b0a2](https://github.com/casonadams/ripwire-rs/commit/be0b0a2c03ee9338a3ff8750b36295422df565db))
* **ingest:** add polyglot crawler and tree-sitter extractors for Tier-1 languages ([a2ce0c5](https://github.com/casonadams/ripwire-rs/commit/a2ce0c56bb2e631a4292aab37e95e3078443299d))
* **ingest:** add remaining 11 grammars and specialized language handlers for 24-language parity ([a1f2b30](https://github.com/casonadams/ripwire-rs/commit/a1f2b303609a7b240e31ac1b0edb3da7d02d3d79))
* **ingest:** add systems and enterprise tree-sitter grammars ([3bc2790](https://github.com/casonadams/ripwire-rs/commit/3bc279037d6635a85acc621ebea1c8fa4835e845))
* **make:** add make validate and make parity targets with cross-repo validator ([07bd1cc](https://github.com/casonadams/ripwire-rs/commit/07bd1cc911af447eac9c62af03138a855c6911ab))
* **man:** add manual pages for rw and ripwire with automatic cargo install ([beb21ab](https://github.com/casonadams/ripwire-rs/commit/beb21abb27c6f6ed466890477819c7bebcae379c))
* **mcp:** complete full 33 MCP tools suite and atomic edit operations ([182176f](https://github.com/casonadams/ripwire-rs/commit/182176f4eb33bf89e466a2707ffde50503ed7f04))
* **metrics:** compute code complexity, readability, and maintenance hotspots ([4f8c866](https://github.com/casonadams/ripwire-rs/commit/4f8c866433dff912826ba2b51ed2721229c19062))
* **metrics:** implement --biggest-first, --nonlocal-state, --lint, and --lint-catalog ([8e0a923](https://github.com/casonadams/ripwire-rs/commit/8e0a923b27e1cb48979d7bd7affb32131f468bea))
* **navigate:** format navigation commands as canonical Ripwire XML ([e6ca76c](https://github.com/casonadams/ripwire-rs/commit/e6ca76c8d0d8632a42671cc95423f6d3ec0e5a1c))
* **navigate:** implement --at, --verify, --pack-task, and --graph-query ([44a139a](https://github.com/casonadams/ripwire-rs/commit/44a139afe44af00b964a97277ac9e456639650b0))
* **packaging:** configure package include for crates.io publishing ([0a224eb](https://github.com/casonadams/ripwire-rs/commit/0a224eb82f3e6f0db9635499e134f721a61766b7))
* **parity:** achieve 100% 1:1 behavioral parity with upstream ripwire across 36 commands ([83c7742](https://github.com/casonadams/ripwire-rs/commit/83c77422750795658207ba1486215b331d0e03f5))
* **parity:** implement wrap command, arity filtering, and html canvas visualizer ([100a6de](https://github.com/casonadams/ripwire-rs/commit/100a6de86b328b7f61e28e9057db31fdf324ee5c))
* **rank:** implement deterministic personalized PageRank with block reductions ([df73fea](https://github.com/casonadams/ripwire-rs/commit/df73fea8d73e770648cbc79803762e055e04738a))
* **rank:** implement Kleinberg HITS algorithm and streaming token budgeting ([9e5c9d5](https://github.com/casonadams/ripwire-rs/commit/9e5c9d5745f0e7eaad19c1867fcea250b9124d86))
* **resolve:** add scope extraction, call qualifiers, and callee deduplication ([919bdde](https://github.com/casonadams/ripwire-rs/commit/919bdde2fed7c849260239b1d094f324d89eaa67))
* **serialize:** align XML schemas and child tags with Ripwire canonical dialect ([5ed0c00](https://github.com/casonadams/ripwire-rs/commit/5ed0c00dd6ad088dc001d87c0f1af9e56423c109))
* **serialize:** implement 64KB streaming minified XML serializer ([a18ae78](https://github.com/casonadams/ripwire-rs/commit/a18ae78d12f134fefc317e23bd42e176f8e7930b))
* **serialize:** implement interactive HTML/SVG call graph export and Louvain community clustering ([0bf1e62](https://github.com/casonadams/ripwire-rs/commit/0bf1e6242f67eb77d26ecb5e08bdfee33b8df94b))
* **skills:** package and install 18 ripwire agent skills with --add-skills ([7affe30](https://github.com/casonadams/ripwire-rs/commit/7affe30d01be7e479e4a1d7a2d5abb7f6bcc093f))
* **slice:** implement ARISE intra-procedural def-use variable slicing and dataflow traversal ([a19506a](https://github.com/casonadams/ripwire-rs/commit/a19506ad6b2979f881675c8599f733a5b95908ef))
* **sql,cli,docs:** implement embedded SQL table lineage, Round 5 CLI verbs, and sync docs ([7217bba](https://github.com/casonadams/ripwire-rs/commit/7217bbaae33ccdde013b998ea7c98590d357ee25))


### Bug Fixes

* **analysis:** resolve Dart analysis gaps, enforce scm query contracts, and minify XML ([43793b0](https://github.com/casonadams/ripwire-rs/commit/43793b06d5ac64f34a40cc3d4f69dfd903be1ebb))
* **build:** add MSVC C11 flags and update repository metadata ([fcecdb0](https://github.com/casonadams/ripwire-rs/commit/fcecdb0dd991e92bc139b79e05a02522dc56ef22))
* **build:** normalize embedded skill paths to forward slashes for windows msvc ([5eba075](https://github.com/casonadams/ripwire-rs/commit/5eba075534d8009b86b201f8574ac1c0a9ad82e4))
* **ci:** configure cccc language filter, bench nextest listing, and test coverage ([809b406](https://github.com/casonadams/ripwire-rs/commit/809b4066fa6a225eba6f2da27d350a5ebb4834b4))
* **ci:** resolve scan-skills exit code, crap score, and test disk io ([9d88076](https://github.com/casonadams/ripwire-rs/commit/9d880767621ae4346bc28e848204185197a9bd49))
* **ci:** update tree-sitter-kotlin upstream branch to main ([644a486](https://github.com/casonadams/ripwire-rs/commit/644a486eaad1c72ae31e215f2fe67e735ef1a61c))
* **cli:** default top_k to 200 in dispatch_default_run matching upstream ripwire ([3dc265d](https://github.com/casonadams/ripwire-rs/commit/3dc265dc6f53be1e51e4a9e66267dad034bdc005))
* **cli:** match Ripwire exit 1 and error reporting on missing navigation symbols ([3e98f34](https://github.com/casonadams/ripwire-rs/commit/3e98f343b815cd5f4d70027c19c1e132c7eb77d3))
* **cli:** resolve CRAP threshold failures on navigation and query serialization ([1404301](https://github.com/casonadams/ripwire-rs/commit/14043014d61addeddeac96be0e863847d824e5cf))
* **cli:** resolve Round 3 DIRT.md retrieval, subdirectory path, and XML schema gaps ([3632a9f](https://github.com/casonadams/ripwire-rs/commit/3632a9fdd9719ce64beffd4cbc672b7f3e09cdd8))
* **clones,cli:** resolve target repository paths in clone detector and fix endpoint splitting in path query ([7083915](https://github.com/casonadams/ripwire-rs/commit/7083915ecac75b43747d4e014bccfdcfb7dcdea5))
* **gate:** validate git refs in merge-scout and fetch full history in CI parity validation ([7137f4d](https://github.com/casonadams/ripwire-rs/commit/7137f4dd1850b9f09192bcaaf28b4fbbac84f01d))
* **git:** implement recency-weighted ownership, bus factor, and real git-derived tool responses ([d742a40](https://github.com/casonadams/ripwire-rs/commit/d742a40cb085065d8a792b11d2dc2f205acf8479))
* **mcp:** decompose scan_local_branch_hits and remove obsolete quality acks ([f233e5a](https://github.com/casonadams/ripwire-rs/commit/f233e5a0f803de8aebd75d007e2c6786fc4c7d48))
* **parity:** achieve 1:1 DOM parity and wall/CPU/RSS superiority across all 67 commands ([a4e4ed8](https://github.com/casonadams/ripwire-rs/commit/a4e4ed80ed8d7bd65971b536899c37c97105bdba))
* **parity:** align exemplar selection, graph-query DSL, and owners output ([a558268](https://github.com/casonadams/ripwire-rs/commit/a558268107ccd9d4edebcf04eb2552ed3d9f5192))
* **parity:** complete 24-repo parity validation and optimize whereis CPU ([f5c7d8f](https://github.com/casonadams/ripwire-rs/commit/f5c7d8fb57a8bbb5e22976d7116adbf6ba39efdd))
* **parity:** implement streaming xml minifier, fix ci parity bash arithmetic, and resolve crap coverage ([01732a9](https://github.com/casonadams/ripwire-rs/commit/01732a95d9f631586fb8a9dea311a273d843aa91))
* **parity:** resolve CRAP complexity scores and enforce unambiguous path matching for --at ([8ab1d36](https://github.com/casonadams/ripwire-rs/commit/8ab1d36cb149302703ab0fb2fc4298e9b41b4261))
* **parity:** resolve DIRT.md git verbs, enforce yq xml validation, and implement missing flags ([10f0383](https://github.com/casonadams/ripwire-rs/commit/10f03831dbc493996575f775366d7a7b84aac9dd))
* **release:** normalize asset naming and tag format ([727ca4a](https://github.com/casonadams/ripwire-rs/commit/727ca4a6141982fea3f91d0885f005e40b2da6b7))
* **release:** package Unix manpage ([c29548e](https://github.com/casonadams/ripwire-rs/commit/c29548ec7f6aa825db962d3b372083b8288bdeb5))
* **skills:** ensure all skills trigger on ripwire and invoke rw binary ([462ad06](https://github.com/casonadams/ripwire-rs/commit/462ad063788f7dd051ec3ef849a555e7a1449c23))
* **www:** restore github repository link in navbar ([46b9703](https://github.com/casonadams/ripwire-rs/commit/46b97030a7f267dc3f508f904b4dd1715be6c8d8))
* **www:** update rust api snippet to ripwire-rs and align branding ([80441bc](https://github.com/casonadams/ripwire-rs/commit/80441bcf3602ae52817c90b32b3e0be87df2f749))


### Performance Improvements

* **cache:** accelerate warm queries and optimize clone candidate extraction ([d7b7dad](https://github.com/casonadams/ripwire-rs/commit/d7b7dada11b333cd50559e7f50695e95e715337c))
* **clones:** cache file bytes in candidate extraction and fast-path co-change capability ([4c23c25](https://github.com/casonadams/ripwire-rs/commit/4c23c257b42de54c811762dc5fb5289079591d33))
* **clones:** inverted index stop-gram filtering and lazy static coupling ([5eba504](https://github.com/casonadams/ripwire-rs/commit/5eba5049d3b1bb768d99715df31da05d2948ba63))
* **clones:** parallelize type-3 clone pair evaluation and direct-scan readability bytes ([c9dd57f](https://github.com/casonadams/ripwire-rs/commit/c9dd57f6ad4f031106177ce53a1c9cba2cb73076))
* **dispatch:** extract primary workflow dispatcher and improve test coverage ([9bec4f2](https://github.com/casonadams/ripwire-rs/commit/9bec4f2869278bb66ac4d8352c73f05d5d286531))
* **hits:** direct CSR slice indexing in HITS power iteration ([457aa92](https://github.com/casonadams/ripwire-rs/commit/457aa92255fa45a3fded2fec4489d2745749ae6b))
* **ingest:** optimize directory crawl, parser reuse, and reference span lookup ([b90f7c4](https://github.com/casonadams/ripwire-rs/commit/b90f7c43478a78e8cad733d43cb67364acc77f6a))
* **ingest:** parallelize symbol and reference extraction via prefix sums ([af6aa10](https://github.com/casonadams/ripwire-rs/commit/af6aa102f5c981f90f0c355431bb05f78b4bb8b4))
* **kgrams:** sort-dedup flat k-gram vectors and thread-local markdown parser ([0a6c9fe](https://github.com/casonadams/ripwire-rs/commit/0a6c9fed57ce4b7f7529e7eb0c3977eaa7262265))
* **metrics:** lazy git history walking and zero-allocation token stream ids ([1d115d0](https://github.com/casonadams/ripwire-rs/commit/1d115d0d382e2f13c420cd4a62b9aa100c78fffe))
* **rank:** precompute reciprocal out-degrees and direct index CSR gather ([a4c14ae](https://github.com/casonadams/ripwire-rs/commit/a4c14aeb3872994b8fcb04abf8face0dce8f61c2))
* **resolve:** stack candidate buffers, parallel reference resolution, and spur matching ([80647f5](https://github.com/casonadams/ripwire-rs/commit/80647f5a7174d4241ae299c8f120933bfc002bba))


### Documentation

* **sync:** update README, gates, workflows, man pages, and skills catalog ([02f7337](https://github.com/casonadams/ripwire-rs/commit/02f73373479121a01bc06fe3fabec3e8c290b043))
* **wrap:** document wrap command and synchronize docs with www ([f93f960](https://github.com/casonadams/ripwire-rs/commit/f93f960bfb58f5a6de7dc12d7109054e52b5090e))
* **www:** format CLI commands as structured cards with operational mechanics ([884e0e8](https://github.com/casonadams/ripwire-rs/commit/884e0e872256fff7b86104cb81294861d7a7418f))


### Miscellaneous Chores

* **docs:** align with code ([8842d11](https://github.com/casonadams/ripwire-rs/commit/8842d1159715faf3a9495228250db7ca880860ad))


### Code Refactoring

* **gate:** format pr_context and reduce cyclomatic complexity ([05f9b1f](https://github.com/casonadams/ripwire-rs/commit/05f9b1f81cb1c0000491bd3862ffdea4aef9e886))

## [0.4.2](https://github.com/casonadams/ripwire-rs/compare/ripwire-v0.4.1...ripwire-v0.4.2) (2026-10-14)


### Bug Fixes

* **analysis:** resolve Dart analysis gaps, enforce scm query contracts, and minify XML ([43793b0](https://github.com/casonadams/ripwire-rs/commit/43793b06d5ac64f34a40cc3d4f69dfd903be1ebb))
* **build:** normalize embedded skill paths to forward slashes for windows msvc ([5eba075](https://github.com/casonadams/ripwire-rs/commit/5eba075534d8009b86b201f8574ac1c0a9ad82e4))
* **cli:** resolve Round 3 DIRT.md retrieval, subdirectory path, and XML schema gaps ([3632a9f](https://github.com/casonadams/ripwire-rs/commit/3632a9fdd9719ce64beffd4cbc672b7f3e09cdd8))
* **www:** restore github repository link in navbar ([46b9703](https://github.com/casonadams/ripwire-rs/commit/46b97030a7f267dc3f508f904b4dd1715be6c8d8))
* **www:** update rust api snippet to ripwire-rs and align branding ([80441bc](https://github.com/casonadams/ripwire-rs/commit/80441bcf3602ae52817c90b32b3e0be87df2f749))

## [0.4.1](https://github.com/casonadams/ripwire-rs/compare/ripwire-v0.4.0...ripwire-v0.4.1) (2026-10-14)


### Bug Fixes

* **ci:** resolve scan-skills exit code, crap score, and test disk io ([9d88076](https://github.com/casonadams/ripwire-rs/commit/9d880767621ae4346bc28e848204185197a9bd49))
* **git:** implement recency-weighted ownership, bus factor, and real git-derived tool responses ([d742a40](https://github.com/casonadams/ripwire-rs/commit/d742a40cb085065d8a792b11d2dc2f205acf8479))
* **mcp:** decompose scan_local_branch_hits and remove obsolete quality acks ([f233e5a](https://github.com/casonadams/ripwire-rs/commit/f233e5a0f803de8aebd75d007e2c6786fc4c7d48))
* **parity:** achieve 1:1 DOM parity and wall/CPU/RSS superiority across all 67 commands ([a4e4ed8](https://github.com/casonadams/ripwire-rs/commit/a4e4ed80ed8d7bd65971b536899c37c97105bdba))
* **parity:** align exemplar selection, graph-query DSL, and owners output ([a558268](https://github.com/casonadams/ripwire-rs/commit/a558268107ccd9d4edebcf04eb2552ed3d9f5192))
* **parity:** complete 24-repo parity validation and optimize whereis CPU ([f5c7d8f](https://github.com/casonadams/ripwire-rs/commit/f5c7d8fb57a8bbb5e22976d7116adbf6ba39efdd))
* **parity:** implement streaming xml minifier, fix ci parity bash arithmetic, and resolve crap coverage ([01732a9](https://github.com/casonadams/ripwire-rs/commit/01732a95d9f631586fb8a9dea311a273d843aa91))
* **parity:** resolve DIRT.md git verbs, enforce yq xml validation, and implement missing flags ([10f0383](https://github.com/casonadams/ripwire-rs/commit/10f03831dbc493996575f775366d7a7b84aac9dd))


### Performance Improvements

* **clones:** inverted index stop-gram filtering and lazy static coupling ([5eba504](https://github.com/casonadams/ripwire-rs/commit/5eba5049d3b1bb768d99715df31da05d2948ba63))
* **metrics:** lazy git history walking and zero-allocation token stream ids ([1d115d0](https://github.com/casonadams/ripwire-rs/commit/1d115d0d382e2f13c420cd4a62b9aa100c78fffe))

## [0.4.0](https://github.com/casonadams/ripwire-rs/compare/ripwire-v0.3.1...ripwire-v0.4.0) (2026-10-13)


### Features

* **bench:** add cargo bench pipeline suite and Makefile bench targets ([6456639](https://github.com/casonadams/ripwire-rs/commit/64566396814fbc573d4c07b695eb1bd9adfa75d7))
* **bench:** add performance and resource benchmark target to Makefile ([d3afaf3](https://github.com/casonadams/ripwire-rs/commit/d3afaf3791591d07d51c8eb12f84631102ac24bc))
* **parity:** implement wrap command, arity filtering, and html canvas visualizer ([100a6de](https://github.com/casonadams/ripwire-rs/commit/100a6de86b328b7f61e28e9057db31fdf324ee5c))


### Bug Fixes

* **ci:** configure cccc language filter, bench nextest listing, and test coverage ([809b406](https://github.com/casonadams/ripwire-rs/commit/809b4066fa6a225eba6f2da27d350a5ebb4834b4))


### Performance Improvements

* **cache:** accelerate warm queries and optimize clone candidate extraction ([d7b7dad](https://github.com/casonadams/ripwire-rs/commit/d7b7dada11b333cd50559e7f50695e95e715337c))
* **dispatch:** extract primary workflow dispatcher and improve test coverage ([9bec4f2](https://github.com/casonadams/ripwire-rs/commit/9bec4f2869278bb66ac4d8352c73f05d5d286531))
* **ingest:** parallelize symbol and reference extraction via prefix sums ([af6aa10](https://github.com/casonadams/ripwire-rs/commit/af6aa102f5c981f90f0c355431bb05f78b4bb8b4))


### Documentation

* **wrap:** document wrap command and synchronize docs with www ([f93f960](https://github.com/casonadams/ripwire-rs/commit/f93f960bfb58f5a6de7dc12d7109054e52b5090e))

## [0.3.1](https://github.com/casonadams/ripwire/compare/ripwire-v0.3.0...ripwire-v0.3.1) (2026-10-12)


### Features

* **ingest:** add Objective-C and Objective-C++ support ([be0b0a2](https://github.com/casonadams/ripwire/commit/be0b0a2c03ee9338a3ff8750b36295422df565db))

## [0.3.0](https://github.com/casonadams/ripwire/compare/ripwire-v0.2.0...ripwire-v0.3.0) (2026-10-12)


### Features

* **arch:** implement --arch layering rules, --mermaid diagrams, and --zoom ([eebcb78](https://github.com/casonadams/ripwire/commit/eebcb783df86083847117b53756e46a284e11fb4))
* **cli:** add top-k, schema legend, test layering, and git-HEAD delta parity ([9d6368a](https://github.com/casonadams/ripwire/commit/9d6368abd8f7c6b01048e4c9d5ac2714adb7ebb7))
* **cli:** complete 1-to-1 feature and flag parity with ripwire engine ([3b44f34](https://github.com/casonadams/ripwire/commit/3b44f348e71d529c343bc13d102c59319e41fbe4))
* **cli:** complete 1:1 parity with CLI mutations, session tools, and advanced queries ([9f3907c](https://github.com/casonadams/ripwire/commit/9f3907c02ac268201bad19fcbfa74b32792d697f))
* **gate:** implement --map-diff, --seams, --pr-context, and --merge-scout ([396d729](https://github.com/casonadams/ripwire/commit/396d729967fdf9187be81b6a7845d27fc2ca342d))
* **gate:** implement short-horizon-churn, nesting, params, quality acks, and exit code 2 contract ([2c9db2f](https://github.com/casonadams/ripwire/commit/2c9db2f4f1ce31499c7fd182c9b9bb08a26339a6))
* **grammars:** add HTML and CSS tree-sitter grammars ([b7f1392](https://github.com/casonadams/ripwire/commit/b7f1392dc20d19c2874c92dc58f79f09f8289601))
* **grammars:** add Scala and Erlang tree-sitter grammars ([2fe8403](https://github.com/casonadams/ripwire/commit/2fe84035e677eb6fd5a8f4215fcab4c1c3e041a9))
* **grammars:** add SQL, Protobuf, GraphQL, and Dockerfile support, expanding to 35 languages ([c951c9a](https://github.com/casonadams/ripwire/commit/c951c9a6681da097940b5d0a3e4bff76cb3dc617))
* **grammars:** add Zig, Solidity, and HCL tree-sitter grammars ([5020560](https://github.com/casonadams/ripwire/commit/50205606f7f8f885aa5f942f5afc9b2504376010))
* **grammars:** expand language support to 31 languages across systems, cloud, functional, and web ([224fe31](https://github.com/casonadams/ripwire/commit/224fe3106447c9a0ad5d212eb763affc8659c2ad))
* **make:** add make validate and make parity targets with cross-repo validator ([07bd1cc](https://github.com/casonadams/ripwire/commit/07bd1cc911af447eac9c62af03138a855c6911ab))
* **man:** add manual pages for rw and ripwire with automatic cargo install ([beb21ab](https://github.com/casonadams/ripwire/commit/beb21abb27c6f6ed466890477819c7bebcae379c))
* **metrics:** implement --biggest-first, --nonlocal-state, --lint, and --lint-catalog ([8e0a923](https://github.com/casonadams/ripwire/commit/8e0a923b27e1cb48979d7bd7affb32131f468bea))
* **navigate:** implement --at, --verify, --pack-task, and --graph-query ([44a139a](https://github.com/casonadams/ripwire/commit/44a139afe44af00b964a97277ac9e456639650b0))
* **parity:** achieve 100% 1:1 behavioral parity with upstream ripwire across 36 commands ([83c7742](https://github.com/casonadams/ripwire/commit/83c77422750795658207ba1486215b331d0e03f5))
* **skills:** package and install 18 ripwire agent skills with --add-skills ([7affe30](https://github.com/casonadams/ripwire/commit/7affe30d01be7e479e4a1d7a2d5abb7f6bcc093f))


### Bug Fixes

* **cli:** default top_k to 200 in dispatch_default_run matching upstream ripwire ([3dc265d](https://github.com/casonadams/ripwire/commit/3dc265dc6f53be1e51e4a9e66267dad034bdc005))
* **clones,cli:** resolve target repository paths in clone detector and fix endpoint splitting in path query ([7083915](https://github.com/casonadams/ripwire/commit/7083915ecac75b43747d4e014bccfdcfb7dcdea5))
* **gate:** validate git refs in merge-scout and fetch full history in CI parity validation ([7137f4d](https://github.com/casonadams/ripwire/commit/7137f4dd1850b9f09192bcaaf28b4fbbac84f01d))
* **parity:** resolve CRAP complexity scores and enforce unambiguous path matching for --at ([8ab1d36](https://github.com/casonadams/ripwire/commit/8ab1d36cb149302703ab0fb2fc4298e9b41b4261))
* **skills:** ensure all skills trigger on ripwire and invoke rw binary ([462ad06](https://github.com/casonadams/ripwire/commit/462ad063788f7dd051ec3ef849a555e7a1449c23))


### Documentation

* **sync:** update README, gates, workflows, man pages, and skills catalog ([02f7337](https://github.com/casonadams/ripwire/commit/02f73373479121a01bc06fe3fabec3e8c290b043))


### Code Refactoring

* **gate:** format pr_context and reduce cyclomatic complexity ([05f9b1f](https://github.com/casonadams/ripwire/commit/05f9b1f81cb1c0000491bd3862ffdea4aef9e886))

## [0.2.0](https://github.com/casonadams/ripwire/compare/ripwire-v0.1.2...ripwire-v0.2.0) (2026-10-11)


### Features

* **cli:** expose all top-level Ripwire workflow flags and XML query serializers ([dce2f10](https://github.com/casonadams/ripwire/commit/dce2f105e8c2ec36ab7c1c196d231ebf9c83fec5))
* **navigate:** format navigation commands as canonical Ripwire XML ([e6ca76c](https://github.com/casonadams/ripwire/commit/e6ca76c8d0d8632a42671cc95423f6d3ec0e5a1c))
* **serialize:** align XML schemas and child tags with Ripwire canonical dialect ([5ed0c00](https://github.com/casonadams/ripwire/commit/5ed0c00dd6ad088dc001d87c0f1af9e56423c109))


### Bug Fixes

* **build:** add MSVC C11 flags and update repository metadata ([fcecdb0](https://github.com/casonadams/ripwire/commit/fcecdb0dd991e92bc139b79e05a02522dc56ef22))
* **cli:** match Ripwire exit 1 and error reporting on missing navigation symbols ([3e98f34](https://github.com/casonadams/ripwire/commit/3e98f343b815cd5f4d70027c19c1e132c7eb77d3))
* **cli:** resolve CRAP threshold failures on navigation and query serialization ([1404301](https://github.com/casonadams/ripwire/commit/14043014d61addeddeac96be0e863847d824e5cf))


### Performance Improvements

* **clones:** cache file bytes in candidate extraction and fast-path co-change capability ([4c23c25](https://github.com/casonadams/ripwire/commit/4c23c257b42de54c811762dc5fb5289079591d33))
* **clones:** parallelize type-3 clone pair evaluation and direct-scan readability bytes ([c9dd57f](https://github.com/casonadams/ripwire/commit/c9dd57f6ad4f031106177ce53a1c9cba2cb73076))
* **hits:** direct CSR slice indexing in HITS power iteration ([457aa92](https://github.com/casonadams/ripwire/commit/457aa92255fa45a3fded2fec4489d2745749ae6b))
* **ingest:** optimize directory crawl, parser reuse, and reference span lookup ([b90f7c4](https://github.com/casonadams/ripwire/commit/b90f7c43478a78e8cad733d43cb67364acc77f6a))
* **kgrams:** sort-dedup flat k-gram vectors and thread-local markdown parser ([0a6c9fe](https://github.com/casonadams/ripwire/commit/0a6c9fed57ce4b7f7529e7eb0c3977eaa7262265))
* **rank:** precompute reciprocal out-degrees and direct index CSR gather ([a4c14ae](https://github.com/casonadams/ripwire/commit/a4c14aeb3872994b8fcb04abf8face0dce8f61c2))
* **resolve:** stack candidate buffers, parallel reference resolution, and spur matching ([80647f5](https://github.com/casonadams/ripwire/commit/80647f5a7174d4241ae299c8f120933bfc002bba))


### Documentation

* **www:** format CLI commands as structured cards with operational mechanics ([884e0e8](https://github.com/casonadams/ripwire/commit/884e0e872256fff7b86104cb81294861d7a7418f))

## [0.1.2](https://github.com/casonadams/ripwire/compare/ripwire-v0.1.1...ripwire-v0.1.2) (2026-10-11)


### Features

* **cli:** implement categorized clap CLI and core MCP stdio server ([f40da01](https://github.com/casonadams/ripwire/commit/f40da015e1ac1ef7e7b08a39ea6f88d5b8cc6e2f))
* **clones:** implement AST clone detector with Type-1/2/3 matching and idiom demotion ([cf47f85](https://github.com/casonadams/ripwire/commit/cf47f85e908dc1889f2f02d0445118169e902404))
* **distribution:** rename crate to ripwire and binary to rw ([a840f28](https://github.com/casonadams/ripwire/commit/a840f2818da638e1007324c1ae00ce2ffead08c6))
* **domain:** implement SoA model and thread-safe string interner ([42ee6cf](https://github.com/casonadams/ripwire/commit/42ee6cfd59cc8aca67da2e135dafe9a7ab5f73b1))
* **gate:** implement pre-commit contract checker and affected test reachability mapper ([f28d1d1](https://github.com/casonadams/ripwire/commit/f28d1d1e7264dffcd6ed02eb749dc1102af71cda))
* **gate:** implement quality delta pre-commit gate and baseline snapshotting ([2744531](https://github.com/casonadams/ripwire/commit/274453162aa0823e68865b69adc6ff0c28ebc562))
* **git:** implement git commit history mining and shotgun surgery co-change detector ([815f95c](https://github.com/casonadams/ripwire/commit/815f95cf96c300e9ff3b89fc8bb4c3ae5e58a7b8))
* **graph:** implement reference resolution ladder and in-edge CSR construction ([aa9317f](https://github.com/casonadams/ripwire/commit/aa9317f883d2dbdad5ce7142eef57893f8ef8972))
* **ingest:** add polyglot crawler and tree-sitter extractors for Tier-1 languages ([a2ce0c5](https://github.com/casonadams/ripwire/commit/a2ce0c56bb2e631a4292aab37e95e3078443299d))
* **ingest:** add remaining 11 grammars and specialized language handlers for 24-language parity ([a1f2b30](https://github.com/casonadams/ripwire/commit/a1f2b303609a7b240e31ac1b0edb3da7d02d3d79))
* **ingest:** add systems and enterprise tree-sitter grammars ([3bc2790](https://github.com/casonadams/ripwire/commit/3bc279037d6635a85acc621ebea1c8fa4835e845))
* **mcp:** complete full 33 MCP tools suite and atomic edit operations ([182176f](https://github.com/casonadams/ripwire/commit/182176f4eb33bf89e466a2707ffde50503ed7f04))
* **metrics:** compute code complexity, readability, and maintenance hotspots ([4f8c866](https://github.com/casonadams/ripwire/commit/4f8c866433dff912826ba2b51ed2721229c19062))
* **packaging:** configure package include for crates.io publishing ([0a224eb](https://github.com/casonadams/ripwire/commit/0a224eb82f3e6f0db9635499e134f721a61766b7))
* **rank:** implement deterministic personalized PageRank with block reductions ([df73fea](https://github.com/casonadams/ripwire/commit/df73fea8d73e770648cbc79803762e055e04738a))
* **rank:** implement Kleinberg HITS algorithm and streaming token budgeting ([9e5c9d5](https://github.com/casonadams/ripwire/commit/9e5c9d5745f0e7eaad19c1867fcea250b9124d86))
* **resolve:** add scope extraction, call qualifiers, and callee deduplication ([919bdde](https://github.com/casonadams/ripwire/commit/919bdde2fed7c849260239b1d094f324d89eaa67))
* **serialize:** implement 64KB streaming minified XML serializer ([a18ae78](https://github.com/casonadams/ripwire/commit/a18ae78d12f134fefc317e23bd42e176f8e7930b))
* **serialize:** implement interactive HTML/SVG call graph export and Louvain community clustering ([0bf1e62](https://github.com/casonadams/ripwire/commit/0bf1e6242f67eb77d26ecb5e08bdfee33b8df94b))
* **slice:** implement ARISE intra-procedural def-use variable slicing and dataflow traversal ([a19506a](https://github.com/casonadams/ripwire/commit/a19506ad6b2979f881675c8599f733a5b95908ef))


### Bug Fixes

* **ci:** update tree-sitter-kotlin upstream branch to main ([644a486](https://github.com/casonadams/ripwire/commit/644a486eaad1c72ae31e215f2fe67e735ef1a61c))

## [0.1.1](https://github.com/casonadams/ripwire/compare/ripwire-v0.1.0...ripwire-v0.1.1) (2026-10-11)


### Features

* **cli:** implement categorized clap CLI and core MCP stdio server ([f40da01](https://github.com/casonadams/ripwire/commit/f40da015e1ac1ef7e7b08a39ea6f88d5b8cc6e2f))
* **clones:** implement AST clone detector with Type-1/2/3 matching and idiom demotion ([cf47f85](https://github.com/casonadams/ripwire/commit/cf47f85e908dc1889f2f02d0445118169e902404))
* **distribution:** rename crate to ripwire and binary to rw ([a840f28](https://github.com/casonadams/ripwire/commit/a840f2818da638e1007324c1ae00ce2ffead08c6))
* **domain:** implement SoA model and thread-safe string interner ([42ee6cf](https://github.com/casonadams/ripwire/commit/42ee6cfd59cc8aca67da2e135dafe9a7ab5f73b1))
* **gate:** implement pre-commit contract checker and affected test reachability mapper ([f28d1d1](https://github.com/casonadams/ripwire/commit/f28d1d1e7264dffcd6ed02eb749dc1102af71cda))
* **gate:** implement quality delta pre-commit gate and baseline snapshotting ([2744531](https://github.com/casonadams/ripwire/commit/274453162aa0823e68865b69adc6ff0c28ebc562))
* **git:** implement git commit history mining and shotgun surgery co-change detector ([815f95c](https://github.com/casonadams/ripwire/commit/815f95cf96c300e9ff3b89fc8bb4c3ae5e58a7b8))
* **graph:** implement reference resolution ladder and in-edge CSR construction ([aa9317f](https://github.com/casonadams/ripwire/commit/aa9317f883d2dbdad5ce7142eef57893f8ef8972))
* **ingest:** add polyglot crawler and tree-sitter extractors for Tier-1 languages ([a2ce0c5](https://github.com/casonadams/ripwire/commit/a2ce0c56bb2e631a4292aab37e95e3078443299d))
* **ingest:** add remaining 11 grammars and specialized language handlers for 24-language parity ([a1f2b30](https://github.com/casonadams/ripwire/commit/a1f2b303609a7b240e31ac1b0edb3da7d02d3d79))
* **ingest:** add systems and enterprise tree-sitter grammars ([3bc2790](https://github.com/casonadams/ripwire/commit/3bc279037d6635a85acc621ebea1c8fa4835e845))
* **mcp:** complete full 33 MCP tools suite and atomic edit operations ([182176f](https://github.com/casonadams/ripwire/commit/182176f4eb33bf89e466a2707ffde50503ed7f04))
* **metrics:** compute code complexity, readability, and maintenance hotspots ([4f8c866](https://github.com/casonadams/ripwire/commit/4f8c866433dff912826ba2b51ed2721229c19062))
* **packaging:** configure package include for crates.io publishing ([0a224eb](https://github.com/casonadams/ripwire/commit/0a224eb82f3e6f0db9635499e134f721a61766b7))
* **rank:** implement deterministic personalized PageRank with block reductions ([df73fea](https://github.com/casonadams/ripwire/commit/df73fea8d73e770648cbc79803762e055e04738a))
* **rank:** implement Kleinberg HITS algorithm and streaming token budgeting ([9e5c9d5](https://github.com/casonadams/ripwire/commit/9e5c9d5745f0e7eaad19c1867fcea250b9124d86))
* **resolve:** add scope extraction, call qualifiers, and callee deduplication ([919bdde](https://github.com/casonadams/ripwire/commit/919bdde2fed7c849260239b1d094f324d89eaa67))
* **serialize:** implement 64KB streaming minified XML serializer ([a18ae78](https://github.com/casonadams/ripwire/commit/a18ae78d12f134fefc317e23bd42e176f8e7930b))
* **serialize:** implement interactive HTML/SVG call graph export and Louvain community clustering ([0bf1e62](https://github.com/casonadams/ripwire/commit/0bf1e6242f67eb77d26ecb5e08bdfee33b8df94b))
* **slice:** implement ARISE intra-procedural def-use variable slicing and dataflow traversal ([a19506a](https://github.com/casonadams/ripwire/commit/a19506ad6b2979f881675c8599f733a5b95908ef))


### Bug Fixes

* **ci:** update tree-sitter-kotlin upstream branch to main ([644a486](https://github.com/casonadams/ripwire/commit/644a486eaad1c72ae31e215f2fe67e735ef1a61c))
