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
                amount: AmountValue::Stat(StatValue::DistinctManaValues(
                    CountFilter::in_your_graveyard(0),
                )),
                power: -1,
                toughness: 0,
            }],
        },
    ],
    ..CardRules::EMPTY
};
