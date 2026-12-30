// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::put_group_counters(
            BattlefieldGroup::YOUR_CREATURES,
            CounterKind::PlusOne,
            2,
        )],
    ),
    ..CardRules::EMPTY
};
