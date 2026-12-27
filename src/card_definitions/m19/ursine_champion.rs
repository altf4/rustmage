pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 5,
            colored: [0, 0, 0, 0, 1, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Grow {
                subject: Subject::Source,
                power: 3,
                toughness: 3,
            },
            Instruction::ChangeCreatureTypesUntilEndTurn {
                subject: Subject::Source,
                types: &["Bear", "Berserker"],
                additional: false,
            },
        ],
        sorcery: false,
        once_per_turn: true,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
