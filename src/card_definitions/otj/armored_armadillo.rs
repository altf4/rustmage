pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility::ward::<1>()],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::SourceToughness,
            power: 1,
            toughness: 0,
        }],
    )],
    ..CardRules::EMPTY
};
