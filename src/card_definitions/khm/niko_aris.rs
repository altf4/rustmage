pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5676),
            amount: AmountValue::ChosenX,
            tapped: false,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
        ),
    ],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(1),
                TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
                &[
                    Instruction::cannot_be_blocked(Subject::Targets),
                    Instruction::DelayTargetEvent {
                        event: DelayedTargetEvent::DealsDamage,
                        ability: 1,
                    },
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-1),
                one(TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND,
                    tapped: true,
                    ..ObjectTarget::ANY
                })),
                &[Instruction::damage_amount(AmountValue::Multiple {
                    value: &AmountValue::Stat(StatValue::CardsDrawnThisTurn),
                    factor: 2,
                })],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-1),
                &[Instruction::create_tokens(Card::from_catalogue_id(5676), 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
