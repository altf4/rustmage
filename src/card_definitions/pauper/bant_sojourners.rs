pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfCycled,
            &[
                Instruction::may(1),
                Instruction::create_tokens(Card(5318), 1),
            ],
        ),
        TriggeredAbility::dies(&[
            Instruction::may(1),
            Instruction::create_tokens(Card(5318), 1),
        ]),
    ],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        2,
        &[ChoiceColor::White],
    ))],
    ..CardRules::EMPTY
};
