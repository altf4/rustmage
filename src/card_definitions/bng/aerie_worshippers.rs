pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesUntapped,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Blue],
                ))],
                1,
            ),
            Instruction::create_tokens(Card::from_catalogue_id(15268), 1),
        ],
    )],
    ..CardRules::EMPTY
};
