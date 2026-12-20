const FOOD: &[Instruction] = &[Instruction::CreateTokens {
    token: Card::from_catalogue_id(5246),
    amount: 1,
    tapped: false,
}];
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
