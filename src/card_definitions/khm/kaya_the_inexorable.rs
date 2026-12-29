pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::SelfOnly,
            destinations: &[crate::engine::Zone::Graveyard, crate::engine::Zone::Exile],
            ..DepartureRule::ANY
        })),
        &[
            Instruction::ReturnEventCardToHand,
            Instruction::create_tokens(Card::from_catalogue_id(5342), 1),
        ],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(1),
                TargetPlan::up_to(
                    1,
                    TargetRule::Filtered {
                        base: &TargetRule::CREATURE,
                        predicate: &TargetPredicate::Nontoken,
                    },
                ),
                &[
                    Instruction::put_counters(Subject::Targets, CounterKind::Ghostform, 1),
                    Instruction::GrantTargetPermanentTrigger(0),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-3),
                one(TargetRule::NONLAND_PERMANENT),
                &[Instruction::EXILE],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-7),
                &[Instruction::CreateEmblem(Card::from_catalogue_id(9305))],
            )
        },
    ],
    ..CardRules::EMPTY
};
