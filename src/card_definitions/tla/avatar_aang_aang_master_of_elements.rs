pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::AddCombatRed(AmountValue::Fixed(2))]),
        TriggeredAbility::untargeted(
            TriggerCondition::BendsYou,
            &[
                Instruction::draw(1),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::ElementsBentThisTurn),
                    minimum: 4,
                    skip: 1,
                },
                Instruction::TransformSource,
            ],
        ),
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
