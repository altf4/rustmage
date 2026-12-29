pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDiesFiltered {
            filter: CreatureFilter {
                artifact: true,
                ..CreatureFilter::ANY
            },
        },
        targets: one(object(16)),
        program: &[Instruction::May { skip: 1 }, Instruction::Untap],
    }],
    ..CardRules::EMPTY
};
