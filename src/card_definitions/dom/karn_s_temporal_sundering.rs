// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::up_to(1, TargetRule::NONLAND_PERMANENT),
        ]),
        &[
            Instruction::ExtraTurnForTargetPlayer { group: 0 },
            Instruction::all_targets(TargetMove::Hand),
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
