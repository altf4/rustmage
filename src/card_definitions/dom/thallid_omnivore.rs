pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        targets: TargetPlan::NONE,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(1),
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::grow(Subject::Source, 2, 2),
            Instruction::IfSacrificedCreatureSubtype {
                subtype: "Saproling",
                skip: 1,
            },
            Instruction::gain_life(2),
        ],
    }],
    ..CardRules::EMPTY
};
