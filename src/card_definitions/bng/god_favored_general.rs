pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesUntapped,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::White],
                ))],
                1,
            ),
            Instruction::create_tokens(Card::from_catalogue_id(19704), 2),
        ],
    )],
    ..CardRules::EMPTY
};
