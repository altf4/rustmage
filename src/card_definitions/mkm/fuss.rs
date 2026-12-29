pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::put_group_counters(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                attacking: true,
                ..CreatureFilter::YOURS
            }]),
            CounterKind::PlusOne,
            1,
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(1654)),
        cost_alternatives: &[ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 2,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
