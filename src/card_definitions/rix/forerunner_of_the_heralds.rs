// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::Search(SearchSpec {
                    filter: SearchFilter::Subtype("Merfolk"),
                    maximum: 1,
                    destination: SearchDestination::Top,
                    tapped: false,
                    reveal: true,
                }),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::OtherSubtypeEntersYou("Merfolk"),
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
