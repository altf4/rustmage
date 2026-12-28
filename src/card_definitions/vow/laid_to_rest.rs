pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledPermanentWithSubtypeDies("Human"),
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureDiesWithCounter {
                relation: CastRelation::You,
                kind: CounterKind::PlusOne,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(2)],
        },
    ],
    ..CardRules::EMPTY
};
