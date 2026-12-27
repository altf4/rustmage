pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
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
