pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControllerHandSize),
                minimum: 2,
                skip: 2,
            },
            Instruction::May { skip: 1 },
            Instruction::DiscardExactlyReflexiveManaValue {
                amount: 2,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_group(
            &[BattlefieldFilter::CREATURE],
            AmountValue::DiscardedCardManaValue,
        )],
    }],
    ..CardRules::EMPTY
};
