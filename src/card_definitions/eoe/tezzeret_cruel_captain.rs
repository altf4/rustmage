// Complete Oracle and pinned XMage implementation.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_ARTIFACT_ENTERS,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Loyalty,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            0,
            one(TargetRule::ARTIFACT_OR_CREATURE),
            &[
                Instruction::Untap(Subject::Targets),
                Instruction::PutCountersOnTargetAllKinds {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AllOf(&[
                    SearchFilter::Artifact,
                    SearchFilter::ManaValue {
                        minimum: 0,
                        maximum: 1,
                    },
                ]),
                1,
            ))],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card(5469))],
        ),
    ],
    ..CardRules::EMPTY
};
