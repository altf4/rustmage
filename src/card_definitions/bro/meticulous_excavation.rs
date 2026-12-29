pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: false,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::your_permanent(0)),
        program: &[
            Instruction::IfTargetHasUnearth { skip: 3 },
            Instruction::ExileTargetsRemember,
            Instruction::ReturnExiledResultToHands,
            Instruction::Skip(1),
            Instruction::RETURN_TO_HAND,
        ],
        guard: ActivationGuard::OwnTurn,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        sorcery: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
