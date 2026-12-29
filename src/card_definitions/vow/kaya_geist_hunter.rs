pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(1),
                TargetPlan::up_to(
                    1,
                    TargetRule::Filtered {
                        base: &TargetRule::YOUR_CREATURE,
                        predicate: &TargetPredicate::Token,
                    },
                ),
                &[
                    Instruction::grant_group(
                        BattlefieldGroup::YOUR_CREATURES,
                        Keywords::DEATHTOUCH,
                    ),
                    Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-2),
                &[Instruction::DoubleControlledTokenCreationThisTurn],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-6),
                &[
                    Instruction::ExileGraveyardRememberCount(PlayerSet::Each),
                    Instruction::CreateTokens {
                        players: PlayerSet::Controller,
                        token: Card::from_catalogue_id(5342),
                        amount: AmountValue::MovedCount,
                        tapped: false,
                    },
                ],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
