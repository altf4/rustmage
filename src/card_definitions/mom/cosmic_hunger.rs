// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::Grouped {
                base: &object(CREATURE_KIND | PLANESWALKER_KIND | BATTLE_KIND),
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[Instruction::power_damage(&[0], 1)],
    ),
    ..CardRules::EMPTY
};
