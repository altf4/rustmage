pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        program: &[
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::YOUR_CONTROL),
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: true,
            },
        ],
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
