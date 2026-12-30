pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(5342),
        1,
    )])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White]))
        },
        one(TargetRule::CREATURE),
        &[Instruction::EXILE],
    )],
    ..CardRules::EMPTY
};
