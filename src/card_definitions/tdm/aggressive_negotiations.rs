// Oracle restricts the player target to an opponent; XMage's TargetPlayer is broader.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPONENT),
            TargetSpec::up_to(1, TargetRule::YOUR_CREATURE),
        ]),
        &[
            Instruction::RevealTargetHandExileNonland,
            Instruction::SelectGroup(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
        ],
    ),
    ..CardRules::EMPTY
};
