const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            1,
            one(TargetRule::Player {
                opponent_only: false,
            }),
            &[
                Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 2, 0, 0])),
                Instruction::Damage(2),
            ],
        ),
        loyalty(
            -3,
            one(object(1 | PLANESWALKER_KIND as u8)),
            &[Instruction::Damage(3)],
        ),
        loyalty(
            -7,
            one(TargetRule::Player {
                opponent_only: false,
            }),
            &[Instruction::DamageTargetPlayerAndTheirPermanents {
                group: 0,
                player_amount: 10,
                permanent_amount: 10,
                kinds: 1 | PLANESWALKER_KIND,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
