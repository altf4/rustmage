pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::CREATURE),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::SelectGroup(1),
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(1829)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
