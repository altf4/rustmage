pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesUntapped,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Red],
                ))],
                1,
            ),
            Instruction::create_tokens(Card::from_catalogue_id(19707), 1),
        ],
    )],
    ..CardRules::EMPTY
};
