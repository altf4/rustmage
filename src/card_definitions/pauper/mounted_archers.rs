pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
        &[Instruction::AllowAdditionalBlocks {
            subject: Subject::Source,
            additional: Some(1),
        }],
    )],
    ..CardRules::EMPTY
};
