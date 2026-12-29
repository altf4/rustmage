pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 3,
            colored: [0, 0, 0, 1, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::Damage(AmountValue::Stat(
            StatValue::CountUnion(&[
                CountFilter {
                    subtype: Some("Wolf"),
                    ..CountFilter::controlled(0)
                },
                CountFilter {
                    subtype: Some("Werewolf"),
                    ..CountFilter::controlled(0)
                },
            ]),
        ))],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    ..CardRules::EMPTY
};
