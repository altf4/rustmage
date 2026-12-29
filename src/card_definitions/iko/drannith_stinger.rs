pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Cycled {
            first_each_turn: false,
        },
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    activated: &[ActivatedAbility::cycling(generic(1))],
    ..CardRules::EMPTY
};
