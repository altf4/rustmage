const WIZARDS: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Wizard"),
    ..CountFilter::controlled(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::create_tapped_tokens(Card(5531), 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(WIZARDS),
                minimum: 4,
                skip: 1,
            },
            Instruction::TransformSource,
        ],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
