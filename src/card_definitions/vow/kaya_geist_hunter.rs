pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(
                1,
                TargetRule::Filtered {
                    base: &TargetRule::YOUR_CREATURE,
                    predicate: &TargetPredicate::Token,
                },
            ),
            &[
                Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::DEATHTOUCH),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::DoubleControlledTokenCreationThisTurn],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[
                Instruction::ExileGraveyardRememberCount(PlayerSet::Each),
                Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5342),
                    amount: AmountValue::MovedCount,
                    tapped: false,
                },
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
