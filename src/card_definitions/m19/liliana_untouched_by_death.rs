// Direct typed behavior from the paired Oracle and pinned XMage sources.
const fn loyalty(
    change: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::MilledSubtypeCount("Zombie"),
                    minimum: 1,
                    skip: 2,
                },
                Instruction::LoseLife(PlayerSet::Opponent, 2),
                Instruction::GainLife(PlayerSet::Controller, 2),
            ],
        ),
        loyalty(
            -2,
            one(TargetRule::Creature),
            &[Instruction::GrowScaled {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Zombie"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                power: -1,
                toughness: -1,
            }],
        ),
        loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::GrantOwnGraveyardSpellSubtypeCastThisTurn(
                "Zombie",
            )],
        ),
    ],
    ..CardRules::EMPTY
};
