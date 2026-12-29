pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::YOUR_CREATURE),
        &[
            Instruction::DistributeCounters {
                kind: CounterKind::PlusOne,
                total: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(1))),
            },
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::VIGILANCE),
        ],
    ),
    ..CardRules::EMPTY
};
