pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OPPONENT_UPKEEP,
        &[Instruction::sacrifice(
            PlayerSet::Opponent,
            SacrificeFilter::CREATURE,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
