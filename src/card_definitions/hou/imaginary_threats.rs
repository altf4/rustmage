pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::RequirePlayersAttacksThisTurn(PlayerSet::Targeted),
            Instruction::PreventKindsUntapInTargetPlayersNextStep(CREATURE_KIND),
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
        program: &[Instruction::draw(1)],
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: true,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
