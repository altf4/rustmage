// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::NONLAND_PERMANENT),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::Destroy,
            Instruction::SelectGroup(1),
            Instruction::put_group_counters(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Targeted,
                    kinds: 1,
                },
                CounterKind::PlusOne,
                1,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
