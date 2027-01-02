pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::mill(PlayerSet::Targeted, 8),
            Instruction::CaptureEntryResult,
            Instruction::ChooseGraveyardReturnFromEither,
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: false,
            },
        ],
    ),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(19979),
            Card::from_catalogue_id(19980),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
