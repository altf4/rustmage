// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::up_to(2, TargetRule::CREATURE),
        ]),
        &[
            Instruction::SelectGroup(0),
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::SelectGroup(1),
            Instruction::Tap(Subject::Targets),
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
        ],
    ),
    ..CardRules::EMPTY
};
