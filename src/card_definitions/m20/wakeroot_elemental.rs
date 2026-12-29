pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 5, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::your_permanent(LAND_KIND)),
        program: &[
            Instruction::Untap(Subject::Targets),
            Instruction::AnimateTargets(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
                base: Some((5, 5)),
                keywords: Keywords::HASTE,
                duration: AnimationDuration::Permanent,
            }),
        ],
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
