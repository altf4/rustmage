// Complete printed obligations from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CounterPlacedByYouOnControlledSubtypes {
                subtypes: &["Goblin", "Orc", "Army"],
            },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::damage(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subtypes: &["Goblin", "Orc", "Army"],
                relation: CastRelation::You,
                subject: DepartureSubject::Other,
                ..DepartureRule::DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::exile_and_play_through_next_turn(1)],
        },
    ],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [0, 0, 1, 1, 0, 0],
                generic: 1,
            },
            ManaCost {
                colored: [0, 0, 2, 0, 0, 0],
                generic: 1,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
