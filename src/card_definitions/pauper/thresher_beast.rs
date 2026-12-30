pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlocked,
        &[Instruction::sacrifice(
            PlayerSet::Opponent,
            SacrificeFilter::LAND,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
