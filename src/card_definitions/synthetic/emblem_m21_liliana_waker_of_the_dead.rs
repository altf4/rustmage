pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::graveyard(1, TargetRelation::Any)),
        program: &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnTargets(ReturnSpec::YOUR_CONTROL),
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: true,
            },
        ],
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
