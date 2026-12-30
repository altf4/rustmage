pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter::battlefield(
                    CastRelation::Opponent,
                    CREATURE_KIND,
                ))),
                minimum: 2,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, -2, -2),
        ],
    }],
    ..CardRules::EMPTY
};
