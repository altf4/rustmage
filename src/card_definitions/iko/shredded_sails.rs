pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Artifact removal",
            targets: one(object(16)),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Four damage to a flier",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::Damage(4)],
        },
    ]),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: true,
        cost: ActivationCost {
            generic: 2,
            discard: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
