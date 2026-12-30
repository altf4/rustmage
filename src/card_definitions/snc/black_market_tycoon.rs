const TREASURES: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Treasure"),
    ..CountFilter::controlled(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::DamagePlayers(
            PlayerSet::Controller,
            AmountValue::Multiple {
                value: &AmountValue::Stat(TREASURES),
                factor: 2,
            },
        )],
    )],
    activated: &[ActivatedAbility::tap(&[Instruction::create_tokens(
        Card(5302),
        1,
    )])],
    ..CardRules::EMPTY
};
