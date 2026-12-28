pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExertCost,
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(16002),
                amount: 1,
                tapped: false,
            },
        ],
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
