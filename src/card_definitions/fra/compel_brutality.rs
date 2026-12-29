// Direct typed rules from complete pinned Oracle and XMage sources; gated pending validation.
const ENEMY: TargetRule = TargetRule::opposing_permanent(CREATURE_KIND | PLANESWALKER_KIND);
const OWN_WALKER: TargetRule = TargetRule::your_permanent(PLANESWALKER_KIND);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature you control deals damage equal to its power to target creature or planeswalker an opponent controls.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(ENEMY),
            ]),
            program: &[Instruction::power_damage(&[0], 1)],
        },
        SpellMode {
            text: "Target planeswalker you control deals damage equal to its loyalty to target creature or planeswalker an opponent controls.",
            targets: TargetPlan::Groups(&[TargetSpec::one(OWN_WALKER), TargetSpec::one(ENEMY)]),
            program: &[Instruction::LoyaltyDamage {
                source: 0,
                recipient: 1,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
