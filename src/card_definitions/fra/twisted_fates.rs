// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::NONLAND_PERMANENT),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::DESTROY,
            Instruction::SelectGroup(1),
            Instruction::put_group_counters(
                BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                CounterKind::PlusOne,
                1,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
