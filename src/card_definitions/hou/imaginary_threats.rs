pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::RequirePlayersAttacksThisTurn(PlayerSet::Targeted),
            Instruction::PreventKindsUntapInTargetPlayersNextStep(1),
        ],
    ),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: true,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
