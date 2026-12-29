pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::return_controlled(
                SacrificeFilter {
                    other: true,
                    ..SacrificeFilter::ANY
                },
                Some(1),
            ),
            Instruction::create_tokens(Card(6677), 1),
        ],
    }],
    extras: &CardExtras {
        toxic: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
