// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[ManaCost::with_symbols(4, &[ChoiceColor::Red])],
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Blue]))
            },
            &[Instruction::draw(2), Instruction::discard(1)],
        )
    }],
    ..CardRules::EMPTY
};
