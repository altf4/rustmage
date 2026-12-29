// Pinned Oracle and complete XMage class: one or two controlled creature sources
// deal their current power as simultaneous damage to an opposing creature.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                rule: TargetRule::YOUR_CREATURE,
                min: 1,
                max: 2,
            },
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[Instruction::power_damage(&[0], 1)],
    ),
    ..CardRules::EMPTY
};
