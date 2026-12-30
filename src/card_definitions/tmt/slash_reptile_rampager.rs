pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
            &[Instruction::damage_players(PlayerSet::Opponent, 2)],
        ),
        TriggeredAbility::attacks(&[Instruction::create_tokens(Card(5245), 1)]),
    ],
    ..CardRules::EMPTY
};
