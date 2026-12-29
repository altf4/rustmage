pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target artifact.",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy target creature with defender.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::DEFENDER),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Smash to Dust deals 1 damage to each creature your opponents control.",
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                AmountValue::Fixed(1),
            )],
        },
    ]),
    ..CardRules::EMPTY
};
