pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::OPPOSING_CREATURE),
        ]),
        &[Instruction::ExchangeToughnessDamage {
            first: 0,
            second: 1,
        }],
    ),
    ..CardRules::EMPTY
};
