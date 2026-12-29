pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceDealtDamage,
        &[
            Instruction::LoseLife(PlayerSet::Controller, AmountValue::DamageEventAmount),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::ControllerLifeAtMostHalfStarting, 1),
                skip: 2,
            },
            Instruction::Untap(Subject::Source),
            Instruction::TransformSource,
        ],
    )],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
