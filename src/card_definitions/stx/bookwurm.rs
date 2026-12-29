pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::gain_life(3),
        Instruction::draw(1),
    ])],
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
            &[Instruction::PutSourceInLibrary {
                origin: crate::engine::Zone::Graveyard,
                position: LibraryPosition::FromTop(3),
            }],
        )
    }],
    ..CardRules::EMPTY
};
