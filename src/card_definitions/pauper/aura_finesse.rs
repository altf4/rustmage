pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(32),
                predicate: &TargetPredicate::Subtype("Aura"),
            }),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[
            Instruction::MoveAuraByGroups {
                attachment: 0,
                recipient: 1,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
