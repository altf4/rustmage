pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Vampire",
            exclude: false,
        },
        &[Instruction::lose_and_gain_life(1)],
    )],
    ..CardRules::EMPTY
};
