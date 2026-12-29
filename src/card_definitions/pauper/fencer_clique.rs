pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
        &[Instruction::PutSourceInLibrary {
            origin: crate::engine::Zone::Battlefield,
            position: LibraryPosition::TOP,
        }],
    )],
    ..CardRules::EMPTY
};
