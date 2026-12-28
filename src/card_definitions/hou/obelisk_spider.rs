// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SourceDealtCombatDamageToCreature,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCountersOnEventPermanent {
                kind: CounterKind::MinusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::CounterPlacedByYou {
                kind: CounterKind::MinusOne,
                filter: CountFilter {
                    zone: CountZone::Battlefield,
                    relation: -1,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                },
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::Opponent, 1),
                Instruction::GainLife(PlayerSet::Controller, 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
