// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    deck_limit: None,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                Instruction::mill(PlayerSet::Controller, 10),
                Instruction::SelectMilled(MilledSelectionSpec {
                    filter: MilledFilter::Kinds(CREATURE_KIND),
                    count: MilledCount::Range {
                        minimum: 0,
                        maximum: 2,
                    },
                    destination: MilledDestination::Battlefield,
                }),
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::up_to(7, TargetRule::YOUR_CREATURE),
            program: &[Instruction::DistributeCounters {
                total: AmountValue::Fixed(7),
                kind: CounterKind::PlusOne,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
                Instruction::GrantControlledCreatureActivationUntilEndOfTurn(0),
                Instruction::ExileBattlefieldSourceReturn {
                    transformed: false,
                    under_owner: false,
                },
            ],
        ),
    ],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(1)),
        one(TargetRule::OPPOSING_CREATURE),
        &[Instruction::FightSource],
    )],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
