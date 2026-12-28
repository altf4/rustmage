pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            life: 2,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeAndDiscardCard,
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(9837), 1)],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
    }],
    ..CardRules::EMPTY
};
