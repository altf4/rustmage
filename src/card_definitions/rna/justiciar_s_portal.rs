pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::CaptureEntryResult,
            Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            },
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::FIRST_STRIKE,
                permanent: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
