// Oracle reviewed; the pinned XMage class is absent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::SourceAttackedThisTurn,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::sacrifice(
            PlayerSet::Controller,
            SacrificeFilter {
                nonland: true,
                ..SacrificeFilter::ANY
            },
            1,
        )],
    )],
    ..CardRules::EMPTY
};
