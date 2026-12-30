pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        &[Instruction::ExileBattlefieldSourceReturn {
            transformed: false,
            under_owner: true,
        }],
    )],
    ..CardRules::EMPTY
};
