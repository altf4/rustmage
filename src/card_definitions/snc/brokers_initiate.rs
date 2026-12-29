pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[ManaCost::with_symbols(4, &[ChoiceColor::Green])],
            ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Blue]))
        },
        &[Instruction::SetBaseStats {
            subject: Subject::Source,
            power: Some(5),
            toughness: Some(5),
        }],
    )],
    ..CardRules::EMPTY
};
