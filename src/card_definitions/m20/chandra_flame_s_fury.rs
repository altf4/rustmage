pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(1, one(TargetRule::Any), &[Instruction::damage(2)]),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::CREATURE),
            &[Instruction::DamageWithController {
                damage: 4,
                controller_damage: AmountValue::Fixed(2),
            }],
        ),
        ActivatedAbility::loyalty(
            -8,
            one(TargetRule::PLAYER),
            &[Instruction::affect_group(
                BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(10),
                    players: GroupDamagePlayers::BeforePermanents(PlayerSet::Targeted),
                    target_amount: 0,
                    exile_if_dies: None,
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
