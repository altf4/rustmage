pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::return_controlled(
            SacrificeFilter::CREATURE,
            None,
        )],
    )],
    ..CardRules::EMPTY
};
