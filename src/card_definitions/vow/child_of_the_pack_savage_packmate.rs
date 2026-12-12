pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 1, 1, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
        cycling: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5412),
            amount: 1,
            tapped: false,
        }],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
