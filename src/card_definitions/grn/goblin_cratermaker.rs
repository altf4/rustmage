pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::modal(&[
            SpellMode {
                text: "Deal 2 damage to target creature",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::damage(2)],
            },
            SpellMode {
                text: "Destroy target colorless nonland permanent",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::NONLAND_PERMANENT,
                    predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(0)),
                }),
                program: &[Instruction::DESTROY],
            },
        ])],
    )],
    ..CardRules::EMPTY
};
