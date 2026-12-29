pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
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
                program: &[Instruction::Destroy],
            },
        ])],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};
