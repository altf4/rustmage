pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(3),
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_SECOND_MAIN,
            targets: TargetPlan::NONE,
            program: &[Instruction::AddManaScaled {
                color: ChoiceColor::Red,
                amount: AmountValue::OpponentLifeLostThisTurn,
            }],
        },
    ],
    ..CardRules::EMPTY
};
