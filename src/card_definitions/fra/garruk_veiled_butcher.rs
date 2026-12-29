// Pinned Oracle and XMage draft; remains gated pending complete review and validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        zone_replacement: Some(ZoneReplacementRule::ExileOpposingCreatureDeathPlain),
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(2),
                TargetPlan::up_to(1, TargetRule::CREATURE),
                &[Instruction::TargetStatsUntilNextTurn {
                    power: -4,
                    toughness: -1,
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-2),
                &[
                    Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 1),
                    Instruction::CreateTokenIfControllerSacrificed(Card(5239)),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-3),
                &[Instruction::OpponentsDiscardTwoDrawUnlessTwoNonland],
            )
        },
    ],
    ..CardRules::EMPTY
};
