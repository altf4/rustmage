pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5251), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::YouAttack,
            &[
                Instruction::draw(1),
                Instruction::PutLandCards {
                    maximum: AmountValue::Fixed(1),
                    tapped: false,
                },
            ],
        ),
    ],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
