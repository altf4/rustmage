pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::SourcePower {
            color: 4,
        })],
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6963)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
