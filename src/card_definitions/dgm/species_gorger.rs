pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::return_controlled(
            SacrificeFilter::CREATURE,
            None,
        )],
    )],
    ..CardRules::EMPTY
};
