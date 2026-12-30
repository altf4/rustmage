// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::CounterRelatedUnlessDiscard { alternative: None }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[
                Instruction::If {
                    guard: StepGuard::at_least(
                        StatValue::Not(&StatValue::LifeGainOccurredThisTurn),
                        1,
                    ),
                    skip: 1,
                },
                Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::ANY, 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
