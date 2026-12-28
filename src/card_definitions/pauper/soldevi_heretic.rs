pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            }),
        ]),
        program: &[
            Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(2),
            },
            Instruction::SelectGroup(1),
            Instruction::MayDrawForPlayer {
                player: PlayerSet::Targeted,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
