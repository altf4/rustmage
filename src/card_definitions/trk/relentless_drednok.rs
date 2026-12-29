// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::LIFELINK,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            &[Instruction::draw(1), Instruction::lose_life(1)],
        )
    }],
    ..CardRules::EMPTY
};
