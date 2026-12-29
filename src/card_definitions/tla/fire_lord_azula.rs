pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::AddCombatRed(AmountValue::Fixed(2))]),
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::at_least(StatValue::SourceAttacking, 1),
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::Any,
                    ordinal: None,
                },
            },
            &[Instruction::COPY_SPELL],
        ),
    ],
    ..CardRules::EMPTY
};
