pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Sliver",
            exclude: false,
        },
        &[Instruction::LoseLife(
            PlayerSet::EventPlayer,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
