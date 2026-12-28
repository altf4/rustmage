const FOOD: &[Instruction] = &[Instruction::create_tokens(Card::from_catalogue_id(5246), 1)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: FOOD,
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDiscarded,
            targets: TargetPlan::NONE,
            program: FOOD,
        },
    ],
    ..CardRules::EMPTY
};
