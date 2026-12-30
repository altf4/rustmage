// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(4, TargetRule::YOUR_CREATURE),
        &[
            Instruction::DistributeCounters {
                total: AmountValue::Fixed(4),
                kind: CounterKind::PlusOne,
            },
            Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::VIGILANCE.union(Keywords::TRAMPLE),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
