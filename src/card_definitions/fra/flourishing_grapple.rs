// Authored from complete pinned Oracle and XMage sources; gated pending validation.
const TARGET: TargetRule = TargetRule::Filtered {
    base: &TargetRule::opposing_permanent(1 | PLANESWALKER_KIND),
    predicate: &TargetPredicate::Colors(9),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TARGET),
            TargetSpec::one(TargetRule::YOUR_CREATURE),
        ]),
        &[
            Instruction::RemoveTargetAbilitiesUntilEndOfTurn,
            Instruction::power_damage(&[1], 0),
        ],
    ),
    ..CardRules::EMPTY
};
