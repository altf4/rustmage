pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfDamaged,
        &[Instruction::sacrifice(
            PlayerSet::Opponent,
            SacrificeFilter::ANY,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
