pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[Instruction::create_tokens(Card::from_catalogue_id(5709), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-1),
                &[Instruction::ExileTopChoosePlay {
                    amount: AmountValue::Fixed(2),
                    next_turn: false,
                }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-2),
                one(TargetRule::OPPOSING_CREATURE),
                &[Instruction::ScheduleAttackTriggerWithTargetThisTurn { ability: 0 }],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-8),
                &[Instruction::CreateEmblem(Card::from_catalogue_id(6982))],
            )
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::DamageToEventObject {
            amount: AmountValue::Stat(StatValue::AllAttackingCreatures),
            remember_subtype: None,
        }],
    )],
    ..CardRules::EMPTY
};
