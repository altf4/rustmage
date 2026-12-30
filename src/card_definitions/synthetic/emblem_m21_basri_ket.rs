pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[
            Instruction::create_tokens(Card(5318), 1),
            Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                1,
            ),
        ],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};
