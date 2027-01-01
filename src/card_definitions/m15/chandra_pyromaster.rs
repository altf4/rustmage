pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Union(&[
                    TargetRule::PLAYER,
                    TargetRule::PLANESWALKER,
                ])),
                TargetSpec::up_to(
                    1,
                    TargetRule::Grouped {
                        base: &TargetRule::CREATURE,
                        constraint: TargetGroupConstraint::ControllerOfPlayerGroup(0),
                    },
                ),
            ]),
            &[
                Instruction::DamageByGroup { first: 1, other: 1 },
                Instruction::SelectGroup(1),
                Instruction::prevent_blocking(Subject::Targets),
            ],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::exile_and_play_this_turn(1)],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(10),
                    result: LibraryExile::Remember,
                },
                Instruction::CopyRememberedExileCastFreeRepeated {
                    kinds: INSTANT_OR_SORCERY,
                    copies: 3,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
