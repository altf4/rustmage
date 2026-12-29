pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Red],
    ))],
    ..CardRules::EMPTY
};
