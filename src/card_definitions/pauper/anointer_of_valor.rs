pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CreatureAttacksWithKeyword {
                relation: CastRelation::Any,
                keyword: Keywords::NONE,
            },
            &[
                Instruction::may_pay(&[ResolutionCost::mana(generic(3))], 1),
                Instruction::ReflexiveForEntering { ability: 1 },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::put_counters(
                Subject::Entering,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
