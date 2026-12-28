pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
                minimum: 4,
                skip: 1,
            },
            Instruction::create_tokens(Card(5570), 1),
        ],
    }],
    ..CardRules::EMPTY
};
