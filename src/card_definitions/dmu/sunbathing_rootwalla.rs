pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
            &[Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::Stat(StatValue::ControllerDomain),
                power: 1,
                toughness: 1,
            }],
        )
    }],
    ..CardRules::EMPTY
};
