pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        &[Instruction::AllowAdditionalBlocks {
            subject: Subject::Source,
            additional: Some(1),
        }],
    )],
    ..CardRules::EMPTY
};
