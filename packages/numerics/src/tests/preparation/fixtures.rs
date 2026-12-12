//! Finite public numeric pins selected by the preparation controls.
//! (´dec:pnprep:fixtures´) (´tab:pnprep:test-source´)
//! Source: `packages/documents/src/pins_graph.rs` at 62a35947, blob 2ee4a880f4175daf180f56cded9d1c241b4a63c1.
//! Values and row identities: `packages/documents/src/pins_graph.toml` at 62a35947, blob 0e9c69699877f11dc7170d3d231f680919f79f6c.
//! The selected rows retain their public scope; this module is a finite test fixture, not a registry.

#[derive(Clone, Copy, Debug)]
pub(super) enum NumberId {
    /// num:numbers:certifying-prefix-work. (public numeric pin; exact source value 4924286).
    CertifyingPrefixWork,
    /// num:numbers:controller-test-bracket-lower. (public numeric pin; exact source value 1/2).
    ControllerTestBracketLower,
    /// num:numbers:controller-test-bracket-upper. (public numeric pin; exact source value 1).
    ControllerTestBracketUpper,
    /// num:numbers:controller-test-cap-equality. (public numeric pin; exact source value 1/37).
    ControllerTestCapEquality,
    /// num:numbers:controller-test-cap-previous. (public numeric pin; exact source value 1).
    ControllerTestCapPrevious,
    /// num:numbers:controller-test-cap-release. (public numeric pin; exact source value 1/100).
    ControllerTestCapRelease,
    /// num:numbers:controller-test-chartered-tilt. (public numeric pin; exact source value 15/8).
    ControllerTestCharteredTilt,
    /// num:numbers:controller-test-deadband-equality. (public numeric pin; exact source value 1/4).
    ControllerTestDeadbandEquality,
    /// num:numbers:controller-test-deadband-equality-previous. (public numeric pin; exact source value 4/37).
    ControllerTestDeadbandEqualityPrevious,
    /// num:numbers:controller-test-down-previous. (public numeric pin; exact source value 2).
    ControllerTestDownPrevious,
    /// num:numbers:controller-test-error. (public numeric pin; exact source value 1/128).
    ControllerTestError,
    /// num:numbers:controller-test-failed-precision. (public numeric pin; exact source value 12).
    ControllerTestFailedPrecision,
    /// num:numbers:controller-test-precision. (public numeric pin; exact source value 13).
    ControllerTestPrecision,
    /// num:numbers:controller-test-previous. (public numeric pin; exact source value 1/2).
    ControllerTestPrevious,
    /// num:numbers:controller-test-quantum. (public numeric pin; exact source value 1/128).
    ControllerTestQuantum,
    /// num:numbers:controller-test-relative-limited-absolute-cap. (public numeric pin; exact source value 1).
    ControllerTestRelativeLimitedAbsoluteCap,
    /// num:numbers:controller-test-ridge-previous. (public numeric pin; exact source value 1/8).
    ControllerTestRidgePrevious,
    /// num:numbers:controller-test-ridge-quantum. (public numeric pin; exact source value 1/1024).
    ControllerTestRidgeQuantum,
    /// num:numbers:controller-test-ridge-relative-cap. (public numeric pin; exact source value 1/2).
    ControllerTestRidgeRelativeCap,
    /// num:numbers:controller-test-scope-precision. (public numeric pin; exact source value 2).
    ControllerTestScopePrecision,
    /// num:numbers:controller-test-steps. (public numeric pin; exact source value 64).
    ControllerTestSteps,
    /// num:numbers:controller-test-stopping-width. (public numeric pin; exact source value 1/1024).
    ControllerTestStoppingWidth,
    /// num:numbers:controller-test-straddling-width. (public numeric pin; exact source value 1/512).
    ControllerTestStraddlingWidth,
    /// num:numbers:controller-test-up-width. (public numeric pin; exact source value 2).
    ControllerTestUpWidth,
    /// num:numbers:controller-test-upward-precision. (public numeric pin; exact source value 14).
    ControllerTestUpwardPrecision,
    /// num:numbers:controller-test-work. (public numeric pin; exact source value 2000000000).
    ControllerTestWork,
    /// num:numbers:direct-activation-work. (public numeric pin; exact source value 9383042).
    DirectActivationWork,
    /// num:numbers:evaluation-work-ceiling. (public numeric pin; exact source value 200000000).
    EvaluationWorkCeiling,
    /// num:numbers:local-box-radius. (public numeric pin; exact source value 1/1024).
    LocalBoxRadius,
    /// num:numbers:local-check-work. (public numeric pin; exact source value 3957559493).
    LocalCheckWork,
    /// num:numbers:local-image-radius-upper. (public numeric pin; exact source value 585515/1073741824).
    LocalImageRadiusUpper,
    /// num:numbers:local-inflation. (public numeric pin; exact source value 2).
    LocalInflation,
    /// num:numbers:local-jacobian-norm-upper. (public numeric pin; exact source value 985301/268435456).
    LocalJacobianNormUpper,
    /// num:numbers:local-reference-residual-radius. (public numeric pin; exact source value 357482302393/77355582226432).
    LocalReferenceResidualRadius,
    /// num:numbers:published-alice-count. (public numeric pin; exact source value 12).
    PublishedAliceCount,
    /// num:numbers:published-alice-hull-lower. (public numeric pin; exact source value 541512095710254351856376438504946505001892195820993417258136919641468676173/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedAliceHullLower,
    /// num:numbers:published-alice-hull-upper. (public numeric pin; exact source value 541512095710254351856376438504946505001892195820993417258136919641468676197/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedAliceHullUpper,
    /// num:numbers:published-alice-intercept. (public numeric pin; exact source value 7/6).
    PublishedAliceIntercept,
    /// num:numbers:published-alice-rate-lower. (public numeric pin; exact source value 541512095710254351856376438504946505001892195820993417258136919641468676173/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedAliceRateLower,
    /// num:numbers:published-alice-rate-upper. (public numeric pin; exact source value 541512095710254351856376438504946505001892195820993417258136919641468676197/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedAliceRateUpper,
    /// num:numbers:published-alice-slope. (public numeric pin; exact source value -1/6).
    PublishedAliceSlope,
    /// num:numbers:published-bob-count. (public numeric pin; exact source value 11).
    PublishedBobCount,
    /// num:numbers:published-bob-hull-lower. (public numeric pin; exact source value 541512095710254351856376438504946505001892195820993417258136919641468676173/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedBobHullLower,
    /// num:numbers:published-bob-hull-upper. (public numeric pin; exact source value 284048753375523914142648119592258137727788780678452750161310068993127820781/250000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedBobHullUpper,
    /// num:numbers:published-bob-intercept. (public numeric pin; exact source value 13/11).
    PublishedBobIntercept,
    /// num:numbers:published-bob-rate-lower. (public numeric pin; exact source value 568097506751047828285296239184516275455577561356905500322620137986255641549/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedBobRateLower,
    /// num:numbers:published-bob-rate-upper. (public numeric pin; exact source value 284048753375523914142648119592258137727788780678452750161310068993127820781/250000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedBobRateUpper,
    /// num:numbers:published-bob-slope. (public numeric pin; exact source value -1/11).
    PublishedBobSlope,
    /// num:numbers:published-candidate-iterations. (public numeric pin; exact source value 18).
    PublishedCandidateIterations,
    /// num:numbers:published-carol-count. (public numeric pin; exact source value 10).
    PublishedCarolCount,
    /// num:numbers:published-carol-hull-lower. (public numeric pin; exact source value 541512095710254351856376438504946505001892195820993417258136919641468676173/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedCarolHullLower,
    /// num:numbers:published-carol-hull-upper. (public numeric pin; exact source value 1149814514852305222227651726205935806002270634985192100709764303569762411437/1000000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedCarolHullUpper,
    /// num:numbers:published-carol-intercept. (public numeric pin; exact source value 6/5).
    PublishedCarolIntercept,
    /// num:numbers:published-carol-rate-lower. (public numeric pin; exact source value 1149814514852305222227651726205935806002270634985192100709764303569762411407/1000000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedCarolRateLower,
    /// num:numbers:published-carol-rate-upper. (public numeric pin; exact source value 1149814514852305222227651726205935806002270634985192100709764303569762411437/1000000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedCarolRateUpper,
    /// num:numbers:published-carol-slope. (public numeric pin; exact source value -1/10).
    PublishedCarolSlope,
    /// num:numbers:published-dave-count. (public numeric pin; exact source value 2).
    PublishedDaveCount,
    /// num:numbers:published-dave-hull-lower. (public numeric pin; exact source value 1).
    PublishedDaveHullLower,
    /// num:numbers:published-dave-hull-upper. (public numeric pin; exact source value 1149814514852305222227651726205935806002270634985192100709764303569762411437/1000000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedDaveHullUpper,
    /// num:numbers:published-dave-intercept. (public numeric pin; exact source value 1).
    PublishedDaveIntercept,
    /// num:numbers:published-dave-rate-lower. (public numeric pin; exact source value 1).
    PublishedDaveRateLower,
    /// num:numbers:published-dave-rate-upper. (public numeric pin; exact source value 1).
    PublishedDaveRateUpper,
    /// num:numbers:published-dave-slope. (public numeric pin; exact source value 0).
    PublishedDaveSlope,
    /// num:numbers:published-eve-count. (public numeric pin; exact source value 8).
    PublishedEveCount,
    /// num:numbers:published-eve-hull-lower. (public numeric pin; exact source value 1).
    PublishedEveHullLower,
    /// num:numbers:published-eve-hull-upper. (public numeric pin; exact source value 1149814514852305222227651726205935806002270634985192100709764303569762411437/1000000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedEveHullUpper,
    /// num:numbers:published-eve-intercept. (public numeric pin; exact source value 9/8).
    PublishedEveIntercept,
    /// num:numbers:published-eve-rate-lower. (public numeric pin; exact source value 9/8).
    PublishedEveRateLower,
    /// num:numbers:published-eve-rate-upper. (public numeric pin; exact source value 9/8).
    PublishedEveRateUpper,
    /// num:numbers:published-eve-slope. (public numeric pin; exact source value 0).
    PublishedEveSlope,
    /// num:numbers:published-fence-lower. (public numeric pin; exact source value 74907257426152611113825863102967903001135317492596050354882151784881205653/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedFenceLower,
    /// num:numbers:published-fence-upper. (public numeric pin; exact source value 2996290297046104444553034524118716120045412699703842014195286071395248231/20000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedFenceUpper,
    /// num:numbers:published-global-contraction-upper. (public numeric pin; exact source value 2996290297046104444553034524118716120045412699703842014195286071395248231/25000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedGlobalContractionUpper,
    /// num:numbers:published-image-alice-lower. (public numeric pin; exact source value 541512095710254351856376438504946505001892195820993417258136919641468676173/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedImageAliceLower,
    /// num:numbers:published-image-alice-upper. (public numeric pin; exact source value 541512095710254351856376438504946505001892195820993417258136919641468676197/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedImageAliceUpper,
    /// num:numbers:published-image-bob-lower. (public numeric pin; exact source value 221718985746048721368645652815925026799241993646055823424105839322877941327/200000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedImageBobLower,
    /// num:numbers:published-image-bob-upper. (public numeric pin; exact source value 1108594928730243606843228264079625133996209968230279117120529196614389706673/1000000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedImageBobUpper,
    /// num:numbers:published-image-carol-lower. (public numeric pin; exact source value 280824332079934064151629193278089535287868642768639427334871742037467162257/250000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedImageCarolLower,
    /// num:numbers:published-image-carol-upper. (public numeric pin; exact source value 1123297328319736256606516773112358141151474571074557709339486968149868649063/1000000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedImageCarolUpper,
    /// num:numbers:published-image-dave-lower. (public numeric pin; exact source value 279611668024175928092197991827989438471414042619796953345452392906209879683/250000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedImageDaveLower,
    /// num:numbers:published-image-dave-upper. (public numeric pin; exact source value 27961166802417592809219799182798943847141404261979695334545239290620987969/25000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedImageDaveUpper,
    /// num:numbers:published-image-eve-lower. (public numeric pin; exact source value 559442753720072326272561844025180458771772376060791094447332114059563492423/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedImageEveLower,
    /// num:numbers:published-image-eve-upper. (public numeric pin; exact source value 223777101488028930509024737610072183508708950424316437778932845623825396973/200000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedImageEveUpper,
    /// num:numbers:published-local-contraction-upper. (public numeric pin; exact source value 14529966121662466844609137066561219529377/250000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedLocalContractionUpper,
    /// num:numbers:published-local-inflation. (public numeric pin; exact source value 2).
    PublishedLocalInflation,
    /// num:numbers:published-local-padding. (public numeric pin; exact source value 0.00000000000000000000000000000000001).
    PublishedLocalPadding,
    /// num:numbers:published-local-radius-upper. (public numeric pin; exact source value 8767210314447/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedLocalRadiusUpper,
    /// num:numbers:published-mass-first. (public numeric pin; exact source value 1/2).
    PublishedMassFirst,
    /// num:numbers:published-mass-fourth. (public numeric pin; exact source value 1/8).
    PublishedMassFourth,
    /// num:numbers:published-mass-second. (public numeric pin; exact source value 1/4).
    PublishedMassSecond,
    /// num:numbers:published-mass-third. (public numeric pin; exact source value 1/8).
    PublishedMassThird,
    /// num:numbers:published-numeraire. (public numeric pin; exact source value 1/10).
    PublishedNumeraire,
    /// num:numbers:published-residual-radius-upper. (public numeric pin; exact source value 19909653387353/1000000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedResidualRadiusUpper,
    /// num:numbers:published-retention. (public numeric pin; exact source value 1).
    PublishedRetention,
    /// num:numbers:published-ridge-image-lower. (public numeric pin; exact source value 0.072857886347658096069917719310122339057638109800352948787450652560445081531298644).
    PublishedRidgeImageLower,
    /// num:numbers:published-ridge-image-upper. (public numeric pin; exact source value 0.072858001450074874759921200725509494900598633307649112778618540831580819787964636).
    PublishedRidgeImageUpper,
    /// num:numbers:published-ridge-root-display. (public numeric pin; exact source value 0.072857921591270216171171639280248918697753369151428381972859331236545986717841527).
    PublishedRidgeRootDisplay,
    /// num:numbers:published-root-bob-lower. (public numeric pin; exact source value 1108594928730243606843228264079625133996209968230279117120529193608892122323/1000000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedRootBobLower,
    /// num:numbers:published-root-bob-upper. (public numeric pin; exact source value 554297464365121803421614132039812566998104984115139558560264596804446477867/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedRootBobUpper,
    /// num:numbers:published-root-carol-lower. (public numeric pin; exact source value 224659465663947251321303354622471628230294914214911541867897392641136444739/200000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedRootCarolLower,
    /// num:numbers:published-root-carol-upper. (public numeric pin; exact source value 561648664159868128303258386556179070575737285537278854669743481602841580933/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedRootCarolUpper,
    /// num:numbers:published-root-dave-lower. (public numeric pin; exact source value 223689334419340742473758393462391550777131234095837562676361917831851797043/200000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedRootDaveLower,
    /// num:numbers:published-root-dave-upper. (public numeric pin; exact source value 27961166802417592809219799182798943847141404261979695334545239728981503691/25000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedRootDaveUpper,
    /// num:numbers:published-root-eve-lower. (public numeric pin; exact source value 1118885507440144652545123688050360917543544752121582188894664226286468435717/1000000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedRootEveLower,
    /// num:numbers:published-root-eve-upper. (public numeric pin; exact source value 22377710148802893050902473761007218350870895042431643777893284525729383973/20000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedRootEveUpper,
    /// num:numbers:published-shape-first. (public numeric pin; exact source value 1).
    PublishedShapeFirst,
    /// num:numbers:published-shape-fourth. (public numeric pin; exact source value 1/8).
    PublishedShapeFourth,
    /// num:numbers:published-shape-second. (public numeric pin; exact source value 1/2).
    PublishedShapeSecond,
    /// num:numbers:published-shape-third. (public numeric pin; exact source value 1/4).
    PublishedShapeThird,
    /// num:numbers:published-standing-inflation-radius. (public numeric pin; exact source value 3066254181021229128478478673909297559195/154008415986242880224369876774687554472119026646131473486596719276728986968474460503806170769353943212).
    PublishedStandingInflationRadius,
    /// num:numbers:published-vouch-alice-bob-coordinate-first. (public numeric pin; exact source value 41/50).
    PublishedVouchAliceBobCoordinateFirst,
    /// num:numbers:published-vouch-alice-bob-coordinate-second. (public numeric pin; exact source value 91/100).
    PublishedVouchAliceBobCoordinateSecond,
    /// num:numbers:published-vouch-alice-bob-radicand. (public numeric pin; exact source value 7462/10000).
    PublishedVouchAliceBobRadicand,
    /// num:numbers:published-vouch-alice-carol-coordinate-first. (public numeric pin; exact source value 14/25).
    PublishedVouchAliceCarolCoordinateFirst,
    /// num:numbers:published-vouch-alice-carol-coordinate-second. (public numeric pin; exact source value 18/25).
    PublishedVouchAliceCarolCoordinateSecond,
    /// num:numbers:published-vouch-alice-carol-radicand. (public numeric pin; exact source value 4032/10000).
    PublishedVouchAliceCarolRadicand,
    /// num:numbers:published-vouch-alice-eve-coordinate-first. (public numeric pin; exact source value 7/20).
    PublishedVouchAliceEveCoordinateFirst,
    /// num:numbers:published-vouch-alice-eve-coordinate-second. (public numeric pin; exact source value 9/20).
    PublishedVouchAliceEveCoordinateSecond,
    /// num:numbers:published-vouch-alice-eve-radicand. (public numeric pin; exact source value 1575/10000).
    PublishedVouchAliceEveRadicand,
    /// num:numbers:published-vouch-bob-carol-coordinate-first. (public numeric pin; exact source value 37/50).
    PublishedVouchBobCarolCoordinateFirst,
    /// num:numbers:published-vouch-bob-carol-coordinate-second. (public numeric pin; exact source value 81/100).
    PublishedVouchBobCarolCoordinateSecond,
    /// num:numbers:published-vouch-bob-carol-radicand. (public numeric pin; exact source value 5994/10000).
    PublishedVouchBobCarolRadicand,
    /// num:numbers:published-vouch-bob-dave-coordinate-first. (public numeric pin; exact source value 3/5).
    PublishedVouchBobDaveCoordinateFirst,
    /// num:numbers:published-vouch-bob-dave-coordinate-second. (public numeric pin; exact source value 39/50).
    PublishedVouchBobDaveCoordinateSecond,
    /// num:numbers:published-vouch-bob-dave-radicand. (public numeric pin; exact source value 468/1000).
    PublishedVouchBobDaveRadicand,
    /// num:numbers:published-vouch-bob-eve-coordinate-first. (public numeric pin; exact source value 21/50).
    PublishedVouchBobEveCoordinateFirst,
    /// num:numbers:published-vouch-bob-eve-coordinate-second. (public numeric pin; exact source value 61/100).
    PublishedVouchBobEveCoordinateSecond,
    /// num:numbers:published-vouch-bob-eve-radicand. (public numeric pin; exact source value 2562/10000).
    PublishedVouchBobEveRadicand,
    /// num:numbers:published-vouch-carol-dave-coordinate-first. (public numeric pin; exact source value 19/25).
    PublishedVouchCarolDaveCoordinateFirst,
    /// num:numbers:published-vouch-carol-dave-coordinate-second. (public numeric pin; exact source value 43/50).
    PublishedVouchCarolDaveCoordinateSecond,
    /// num:numbers:published-vouch-carol-dave-radicand. (public numeric pin; exact source value 6536/10000).
    PublishedVouchCarolDaveRadicand,
    /// num:numbers:published-vouch-carol-eve-coordinate-first. (public numeric pin; exact source value 17/25).
    PublishedVouchCarolEveCoordinateFirst,
    /// num:numbers:published-vouch-carol-eve-coordinate-second. (public numeric pin; exact source value 79/100).
    PublishedVouchCarolEveCoordinateSecond,
    /// num:numbers:published-vouch-carol-eve-radicand. (public numeric pin; exact source value 5372/10000).
    PublishedVouchCarolEveRadicand,
    /// num:numbers:published-vouch-dave-eve-coordinate-first. (public numeric pin; exact source value 18/25).
    PublishedVouchDaveEveCoordinateFirst,
    /// num:numbers:published-vouch-dave-eve-coordinate-second. (public numeric pin; exact source value 83/100).
    PublishedVouchDaveEveCoordinateSecond,
    /// num:numbers:published-vouch-dave-eve-radicand. (public numeric pin; exact source value 5976/10000).
    PublishedVouchDaveEveRadicand,
    /// num:numbers:published-wall-lower. (public numeric pin; exact source value 250927425738473888861741368970320969988646825074039496451178482151187942819/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedWallLower,
    /// num:numbers:published-wall-upper. (public numeric pin; exact source value 250927425738473888861741368970320969988646825074039496451178482151187942961/500000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedWallUpper,
    /// num:numbers:published-width-lower. (public numeric pin; exact source value 149814514852305222227651726205935806002270634985192100709764303569762411407/1000000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedWidthLower,
    /// num:numbers:published-width-upper. (public numeric pin; exact source value 149814514852305222227651726205935806002270634985192100709764303569762411437/1000000000000000000000000000000000000000000000000000000000000000000000000000).
    PublishedWidthUpper,
    /// num:numbers:quarter-hop-pair-work. (public numeric pin; exact source value 218608).
    QuarterHopPairWork,
    /// num:numbers:quarter-power-certificate-bytes. (public numeric pin; exact source value 6349).
    QuarterPowerCertificateBytes,
    /// num:numbers:quarter-power-output-ceiling-bytes. (public numeric pin; exact source value 1924854).
    QuarterPowerOutputCeilingBytes,
    /// num:numbers:quarter-power-request-work. (public numeric pin; exact source value 22147931).
    QuarterPowerRequestWork,
    /// num:numbers:reference-bisection-fifth-work. (public numeric pin; exact source value 20292810).
    ReferenceBisectionFifthWork,
    /// num:numbers:reference-bisection-first-work. (public numeric pin; exact source value 19867093).
    ReferenceBisectionFirstWork,
    /// num:numbers:reference-bisection-fourth-work. (public numeric pin; exact source value 20078015).
    ReferenceBisectionFourthWork,
    /// num:numbers:reference-bisection-second-work. (public numeric pin; exact source value 20284573).
    ReferenceBisectionSecondWork,
    /// num:numbers:reference-bisection-sixth-work. (public numeric pin; exact source value 20466889).
    ReferenceBisectionSixthWork,
    /// num:numbers:reference-bisection-third-work. (public numeric pin; exact source value 20007742).
    ReferenceBisectionThirdWork,
    /// num:numbers:reference-box-map-work. (public numeric pin; exact source value 1347009880).
    ReferenceBoxMapWork,
    /// num:numbers:reference-candidate-coordinate. (public numeric pin; exact source value 11/10).
    ReferenceCandidateCoordinate,
    /// num:numbers:reference-candidate-iterations. (public numeric pin; exact source value 0).
    ReferenceCandidateIterations,
    /// num:numbers:reference-eighth-prefix-work. (public numeric pin; exact source value 75081871).
    ReferenceEighthPrefixWork,
    /// num:numbers:reference-half-prefix-work. (public numeric pin; exact source value 34929785).
    ReferenceHalfPrefixWork,
    /// num:numbers:reference-image-first-radius. (public numeric pin; exact source value 24536635/18885640192).
    ReferenceImageFirstRadius,
    /// num:numbers:reference-lower-sign-work. (public numeric pin; exact source value 18691604).
    ReferenceLowerSignWork,
    /// num:numbers:reference-one-map-radius. (public numeric pin; exact source value 252865445/9442820096).
    ReferenceOneMapRadius,
    /// num:numbers:reference-point-map-work. (public numeric pin; exact source value 528817445).
    ReferencePointMapWork,
    /// num:numbers:reference-production-work. (public numeric pin; exact source value 155927977).
    ReferenceProductionWork,
    /// num:numbers:reference-quarter-prefix-work. (public numeric pin; exact source value 54797106).
    ReferenceQuarterPrefixWork,
    /// num:numbers:reference-sixteenth-prefix-work. (public numeric pin; exact source value 95089873).
    ReferenceSixteenthPrefixWork,
    /// num:numbers:reference-sixty-fourth-prefix-work. (public numeric pin; exact source value 135460828).
    ReferenceSixtyFourthPrefixWork,
    /// num:numbers:reference-thirty-second-prefix-work. (public numeric pin; exact source value 115168018).
    ReferenceThirtySecondPrefixWork,
    /// num:numbers:reference-upper-sign-work. (public numeric pin; exact source value 16223174).
    ReferenceUpperSignWork,
    /// num:numbers:reference-wall-lower. (public numeric pin; exact source value 1/2).
    ReferenceWallLower,
    /// num:numbers:reference-wall-upper. (public numeric pin; exact source value 65/128).
    ReferenceWallUpper,
    /// num:numbers:reference-work-ceiling. (public numeric pin; exact source value 2000000000).
    ReferenceWorkCeiling,
    /// num:numbers:ridge-bracket-lower. (public numeric pin; exact source value 679/10000).
    RidgeBracketLower,
    /// num:numbers:ridge-bracket-upper. (public numeric pin; exact source value 17/250).
    RidgeBracketUpper,
    /// num:numbers:ridge-certificate-failed-precision. (public numeric pin; exact source value 20).
    RidgeCertificateFailedPrecision,
    /// num:numbers:ridge-certificate-precision. (public numeric pin; exact source value 21).
    RidgeCertificatePrecision,
    /// num:numbers:ridge-certificate-work. (public numeric pin; exact source value 119541482).
    RidgeCertificateWork,
    /// num:numbers:ridge-comparison-certificate-work. (public numeric pin; exact source value 153945510).
    RidgeComparisonCertificateWork,
    /// num:numbers:ridge-comparison-failed-precision. (public numeric pin; exact source value 28).
    RidgeComparisonFailedPrecision,
    /// num:numbers:ridge-comparison-precision. (public numeric pin; exact source value 29).
    RidgeComparisonPrecision,
    /// num:numbers:ridge-concavity-depth-ceiling. (public numeric pin; exact source value 8).
    RidgeConcavityDepthCeiling,
    /// num:numbers:ridge-image-lower. (public numeric pin; exact source value 679/9321).
    RidgeImageLower,
    /// num:numbers:ridge-image-upper. (public numeric pin; exact source value 17/233).
    RidgeImageUpper,
    /// num:numbers:ridge-independent-bracket-lower. (public numeric pin; exact source value 3/50).
    RidgeIndependentBracketLower,
    /// num:numbers:ridge-independent-bracket-upper. (public numeric pin; exact source value 3/40).
    RidgeIndependentBracketUpper,
    /// num:numbers:ridge-lower-comparison-work. (public numeric pin; exact source value 19048378).
    RidgeLowerComparisonWork,
    /// num:numbers:ridge-rational-neighbor-step. (public numeric pin; exact source value 1/1000000).
    RidgeRationalNeighborStep,
    /// num:numbers:ridge-upper-comparison-work. (public numeric pin; exact source value 19042259).
    RidgeUpperComparisonWork,
    /// num:numbers:second-activation-session-work. (public numeric pin; exact source value 10685294).
    SecondActivationSessionWork,
    /// num:numbers:third-hop-pair-work. (public numeric pin; exact source value 6182071).
    ThirdHopPairWork,
    /// num:numbers:verification-composition-bits. (public numeric pin; exact source value 32).
    VerificationCompositionBits,
    /// num:numbers:verification-trial-work-ceiling. (public numeric pin; exact source value 20000000000).
    VerificationTrialWorkCeiling,
    /// num:numbers:wall-gain-request-work. (public numeric pin; exact source value 15858856).
    WallGainRequestWork,
}

const VALUES: [&str; 190] = [
    "4924286",
    "1/2",
    "1",
    "1/37",
    "1",
    "1/100",
    "15/8",
    "1/4",
    "4/37",
    "2",
    "1/128",
    "12",
    "13",
    "1/2",
    "1/128",
    "1",
    "1/8",
    "1/1024",
    "1/2",
    "2",
    "64",
    "1/1024",
    "1/512",
    "2",
    "14",
    "2000000000",
    "9383042",
    "200000000",
    "1/1024",
    "3957559493",
    "585515/1073741824",
    "2",
    "985301/268435456",
    "357482302393/77355582226432",
    "12",
    "541512095710254351856376438504946505001892195820993417258136919641468676173/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "541512095710254351856376438504946505001892195820993417258136919641468676197/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "7/6",
    "541512095710254351856376438504946505001892195820993417258136919641468676173/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "541512095710254351856376438504946505001892195820993417258136919641468676197/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "-1/6",
    "11",
    "541512095710254351856376438504946505001892195820993417258136919641468676173/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "284048753375523914142648119592258137727788780678452750161310068993127820781/250000000000000000000000000000000000000000000000000000000000000000000000000",
    "13/11",
    "568097506751047828285296239184516275455577561356905500322620137986255641549/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "284048753375523914142648119592258137727788780678452750161310068993127820781/250000000000000000000000000000000000000000000000000000000000000000000000000",
    "-1/11",
    "18",
    "10",
    "541512095710254351856376438504946505001892195820993417258136919641468676173/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "1149814514852305222227651726205935806002270634985192100709764303569762411437/1000000000000000000000000000000000000000000000000000000000000000000000000000",
    "6/5",
    "1149814514852305222227651726205935806002270634985192100709764303569762411407/1000000000000000000000000000000000000000000000000000000000000000000000000000",
    "1149814514852305222227651726205935806002270634985192100709764303569762411437/1000000000000000000000000000000000000000000000000000000000000000000000000000",
    "-1/10",
    "2",
    "1",
    "1149814514852305222227651726205935806002270634985192100709764303569762411437/1000000000000000000000000000000000000000000000000000000000000000000000000000",
    "1",
    "1",
    "1",
    "0",
    "8",
    "1",
    "1149814514852305222227651726205935806002270634985192100709764303569762411437/1000000000000000000000000000000000000000000000000000000000000000000000000000",
    "9/8",
    "9/8",
    "9/8",
    "0",
    "74907257426152611113825863102967903001135317492596050354882151784881205653/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "2996290297046104444553034524118716120045412699703842014195286071395248231/20000000000000000000000000000000000000000000000000000000000000000000000000",
    "2996290297046104444553034524118716120045412699703842014195286071395248231/25000000000000000000000000000000000000000000000000000000000000000000000000",
    "541512095710254351856376438504946505001892195820993417258136919641468676173/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "541512095710254351856376438504946505001892195820993417258136919641468676197/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "221718985746048721368645652815925026799241993646055823424105839322877941327/200000000000000000000000000000000000000000000000000000000000000000000000000",
    "1108594928730243606843228264079625133996209968230279117120529196614389706673/1000000000000000000000000000000000000000000000000000000000000000000000000000",
    "280824332079934064151629193278089535287868642768639427334871742037467162257/250000000000000000000000000000000000000000000000000000000000000000000000000",
    "1123297328319736256606516773112358141151474571074557709339486968149868649063/1000000000000000000000000000000000000000000000000000000000000000000000000000",
    "279611668024175928092197991827989438471414042619796953345452392906209879683/250000000000000000000000000000000000000000000000000000000000000000000000000",
    "27961166802417592809219799182798943847141404261979695334545239290620987969/25000000000000000000000000000000000000000000000000000000000000000000000000",
    "559442753720072326272561844025180458771772376060791094447332114059563492423/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "223777101488028930509024737610072183508708950424316437778932845623825396973/200000000000000000000000000000000000000000000000000000000000000000000000000",
    "14529966121662466844609137066561219529377/250000000000000000000000000000000000000000000000000000000000000000000000000",
    "2",
    "0.00000000000000000000000000000000001",
    "8767210314447/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "1/2",
    "1/8",
    "1/4",
    "1/8",
    "1/10",
    "19909653387353/1000000000000000000000000000000000000000000000000000000000000000000000000000",
    "1",
    "0.072857886347658096069917719310122339057638109800352948787450652560445081531298644",
    "0.072858001450074874759921200725509494900598633307649112778618540831580819787964636",
    "0.072857921591270216171171639280248918697753369151428381972859331236545986717841527",
    "1108594928730243606843228264079625133996209968230279117120529193608892122323/1000000000000000000000000000000000000000000000000000000000000000000000000000",
    "554297464365121803421614132039812566998104984115139558560264596804446477867/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "224659465663947251321303354622471628230294914214911541867897392641136444739/200000000000000000000000000000000000000000000000000000000000000000000000000",
    "561648664159868128303258386556179070575737285537278854669743481602841580933/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "223689334419340742473758393462391550777131234095837562676361917831851797043/200000000000000000000000000000000000000000000000000000000000000000000000000",
    "27961166802417592809219799182798943847141404261979695334545239728981503691/25000000000000000000000000000000000000000000000000000000000000000000000000",
    "1118885507440144652545123688050360917543544752121582188894664226286468435717/1000000000000000000000000000000000000000000000000000000000000000000000000000",
    "22377710148802893050902473761007218350870895042431643777893284525729383973/20000000000000000000000000000000000000000000000000000000000000000000000000",
    "1",
    "1/8",
    "1/2",
    "1/4",
    "3066254181021229128478478673909297559195/154008415986242880224369876774687554472119026646131473486596719276728986968474460503806170769353943212",
    "41/50",
    "91/100",
    "7462/10000",
    "14/25",
    "18/25",
    "4032/10000",
    "7/20",
    "9/20",
    "1575/10000",
    "37/50",
    "81/100",
    "5994/10000",
    "3/5",
    "39/50",
    "468/1000",
    "21/50",
    "61/100",
    "2562/10000",
    "19/25",
    "43/50",
    "6536/10000",
    "17/25",
    "79/100",
    "5372/10000",
    "18/25",
    "83/100",
    "5976/10000",
    "250927425738473888861741368970320969988646825074039496451178482151187942819/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "250927425738473888861741368970320969988646825074039496451178482151187942961/500000000000000000000000000000000000000000000000000000000000000000000000000",
    "149814514852305222227651726205935806002270634985192100709764303569762411407/1000000000000000000000000000000000000000000000000000000000000000000000000000",
    "149814514852305222227651726205935806002270634985192100709764303569762411437/1000000000000000000000000000000000000000000000000000000000000000000000000000",
    "218608",
    "6349",
    "1924854",
    "22147931",
    "20292810",
    "19867093",
    "20078015",
    "20284573",
    "20466889",
    "20007742",
    "1347009880",
    "11/10",
    "0",
    "75081871",
    "34929785",
    "24536635/18885640192",
    "18691604",
    "252865445/9442820096",
    "528817445",
    "155927977",
    "54797106",
    "95089873",
    "135460828",
    "115168018",
    "16223174",
    "1/2",
    "65/128",
    "2000000000",
    "679/10000",
    "17/250",
    "20",
    "21",
    "119541482",
    "153945510",
    "28",
    "29",
    "8",
    "679/9321",
    "17/233",
    "3/50",
    "3/40",
    "19048378",
    "1/1000000",
    "19042259",
    "10685294",
    "6182071",
    "32",
    "20000000000",
    "15858856",
];

impl NumberId {
    pub(super) fn value(self) -> &'static str {
        VALUES[self as usize]
    }
    pub(super) fn integer(self) -> u64 {
        self.value().parse().expect("selected source integer pin")
    }
}

/// Source: `packages/documents/src/design_constants.rs` at 62a35947, blob 560b56cdc9f0fd3d9b628bd4aa09f2f237244f26; `EpochWallFloorRational`.
pub(super) fn epoch_wall_floor_rational() -> &'static str {
    "3/37"
}

/// CC0-1.0 documentary definition strings from docs/datasets/org.peer-network.design.constants.json
/// at 62a35947, blob db63561157b07ecd547a5da6546422e015969458.
/// Returns only the eight selected source row definition fields; unknown keys refuse.
pub(super) fn published(key: &str) -> &'static str {
    match key {
        "fixture.wall.width" | "const.comparator.policy_floor" => "1", // both definition.value
        "const.activation.eta_sq" => "1/400",                          // definition.expr
        "const.epoch.step_abs" => "0.10",                              // definition.value
        "const.epoch.step_rel" => "1/4",                               // definition.expr
        "const.epoch.deadband" => "1/20",                              // definition.expr
        "bound.dynamics.ridge_p_hi" => "0.0679102",                    // definition.value
        "bound.dynamics.ridge_p_lo" => "0.0679101",                    // definition.value
        _ => panic!("unselected documentary source key: {key}"),
    }
}
