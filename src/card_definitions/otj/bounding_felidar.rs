pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 7),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWhileSaddled,
        &[
            Instruction::put_group_counters(
                BattlefieldGroup::YOUR_OTHER_CREATURES,
                CounterKind::PlusOne,
                1,
            ),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter {
                    other: true,
                    ..CountFilter::controlled(CREATURE_KIND)
                })),
            ),
        ],
    )],
    activated: &[ActivatedAbility::saddle::<2>()],
    ..CardRules::EMPTY
};
