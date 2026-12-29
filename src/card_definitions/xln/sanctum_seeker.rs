pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Vampire",
            exclude: false,
        },
        &[
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    )],
    ..CardRules::EMPTY
};
