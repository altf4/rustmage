pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::IfSacrificedOutlaw { skip: 1 },
            Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
        ],
    )],
    ..CardRules::EMPTY
};
