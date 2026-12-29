pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceDealtDamage,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Each player loses 1 life.",
                &[Instruction::LoseLife(
                    PlayerSet::Each,
                    AmountValue::Fixed(1),
                )],
            ),
            SpellMode::untargeted(
                "Each player gains 1 life.",
                &[Instruction::GainLife(
                    PlayerSet::Each,
                    AmountValue::Fixed(1),
                )],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
