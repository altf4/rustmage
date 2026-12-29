pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5259), 1)]),
        TriggeredAbility::dies(&[Instruction::scry(2)]),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White])),
        &[Instruction::SacrificeSource],
    )],
    ..CardRules::EMPTY
};
