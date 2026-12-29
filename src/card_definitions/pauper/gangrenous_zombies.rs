pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageControlled {
            players: Some(PlayerSet::Each),
            controllers: PlayerSet::Each,
            kinds: 1,
            amount: AmountValue::Sum(&[
                AmountValue::Fixed(1),
                AmountValue::Stat(StatValue::ControlsSnowLandSubtype("Swamp")),
            ]),
        }],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
