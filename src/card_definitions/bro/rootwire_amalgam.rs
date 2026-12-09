pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 3,
            colored: [0, 0, 0, 0, 2, 0],
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokenSizedFromSourcePower {
            token: Card::from_catalogue_id(6971),
            multiplier: 3,
            keywords: Keywords::HASTE,
        }],
        sorcery: true,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6965)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
