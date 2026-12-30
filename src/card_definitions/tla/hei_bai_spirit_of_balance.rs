const OFFER: TriggeredAbility = TriggeredAbility::enters(&[
    Instruction::may_sacrifice(
        SacrificeFilter {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            ..SacrificeFilter::OTHER_CREATURE
        },
        1,
    ),
    Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
]);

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
            program: &[Instruction::PutSavedCounters {
                from: TriggerObject::Event,
                subject: Subject::Targets,
            }],
        },
    ],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(2, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
