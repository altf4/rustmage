pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::PROTECTION_BLACK,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
        },
        &[Instruction::PreventNextSourceDamageToAll {
            color: ChoiceColor::Black,
        }],
    )],
    ..CardRules::EMPTY
};
