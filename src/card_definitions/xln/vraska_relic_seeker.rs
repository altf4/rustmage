// Direct typed rules from the pinned Oracle and XMage sources.
const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets,
        program,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            2,
            TargetPlan::NONE,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(17203),
                1,
            )],
        ),
        loyalty(
            -3,
            one(object(1 | 16 | 32)),
            &[
                Instruction::Destroy,
                Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
            ],
        ),
        loyalty(
            -10,
            one(TargetRule::Player {
                opponent_only: false,
            }),
            &[Instruction::SetPlayersLife {
                players: PlayerSet::Targeted,
                value: ResolvedStatValue::Fixed(1),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
