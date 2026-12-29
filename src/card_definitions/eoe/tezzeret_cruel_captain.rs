// Complete Oracle and pinned XMage implementation.
const fn loyalty(amount: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(amount),
        ..ActivationCost::ZERO
    }
}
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
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                loyalty(0),
                one(TargetRule::ARTIFACT_OR_CREATURE),
                &[
                    Instruction::Untap(Subject::Targets),
                    Instruction::PutCountersOnTargetAllKinds {
                        kinds: CREATURE_KIND | ARTIFACT_KIND,
                        kind: CounterKind::PlusOne,
                        amount: 1,
                    },
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(-3),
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
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(loyalty(-7), &[Instruction::CreateEmblem(Card(5469))])
        },
    ],
    ..CardRules::EMPTY
};
