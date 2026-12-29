const OFFER: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SelfEnters,
    targets: TargetPlan::NONE,
    program: &[
        Instruction::may_sacrifice(
            SacrificeFilter {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            },
            1,
        ),
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
    ],
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        OFFER,
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            ..OFFER
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                ..DepartureRule::ANY
            }),
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::PutEventCountersOnTargets],
        },
    ],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [1, 0, 1, 0, 0, 0],
                generic: 2,
            },
            ManaCost {
                colored: [2, 0, 0, 0, 0, 0],
                generic: 2,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
