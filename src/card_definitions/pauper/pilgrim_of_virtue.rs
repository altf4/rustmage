pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::PROTECTION_BLACK,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 0,
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PreventNextSourceDamageToAll {
            color: ChoiceColor::Black,
        }],
        sorcery: false,
        exhaust: false,
        once_per_turn: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
