pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        &[
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::YOUR_CONTROL),
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::INDESTRUCTIBLE,
                permanent: true,
            },
            Instruction::If {
                guard: StepGuard::YourTurn,
                skip: 1,
            },
            Instruction::scry(2),
        ],
    ),
    ..CardRules::EMPTY
};
