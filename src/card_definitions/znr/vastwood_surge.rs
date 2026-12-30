pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 2, true)),
            Instruction::IfKicked { skip: 1 },
            Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                2,
            ),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(generic(4)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
