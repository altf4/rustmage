pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(2), Instruction::discard(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Discarded {
                relation: CastRelation::You,
                one_or_more: false,
            },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::TargetStatsScaledUntilNextTurn {
                amount: AmountValue::Stat(StatValue::DistinctManaValues(CountFilter {
                    zone: CountZone::Graveyard,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: true,
                })),
                power: -1,
                toughness: 0,
            }],
        },
    ],
    ..CardRules::EMPTY
};
