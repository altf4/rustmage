// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::Union(&[
                TargetRule::PLAYER,
                TargetRule::PLANESWALKER,
            ])),
            &[Instruction::damage(2)],
        ),
        ActivatedAbility::loyalty(-2, one(TargetRule::CREATURE), &[Instruction::damage(2)]),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::DamageOpponentsRecordPlayers(AmountValue::Fixed(6)),
                Instruction::CreateEmblems {
                    players: PlayerSet::RecordedDamagePlayers,
                    factory: Card::from_catalogue_id(18872),
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
