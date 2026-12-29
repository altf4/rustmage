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
        loyalty(1, one(TargetRule::Any), &[Instruction::damage(2)]),
        loyalty(
            -2,
            one(TargetRule::Creature),
            &[Instruction::DamageWithController {
                damage: 4,
                controller_damage: AmountValue::Fixed(2),
            }],
        ),
        loyalty(
            -8,
            one(TargetRule::Player {
                opponent_only: false,
            }),
            &[Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Targeted,
                    kinds: 1,
                },
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(10),
                    players: GroupDamagePlayers::BeforePermanents(PlayerSet::Targeted),
                    target_amount: 0,
                },
            )],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
