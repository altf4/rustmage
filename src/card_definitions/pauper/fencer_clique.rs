pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLUE),
        &[Instruction::PutSourceInLibrary {
            origin: crate::engine::Zone::Battlefield,
            position: LibraryPosition::TOP,
        }],
    )],
    ..CardRules::EMPTY
};
