// Pinned Oracle and XMage: ward and basic landcycling remain independent abilities.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::ward::<2>()],
    activated: &[ActivatedAbility::cycling_with(
        generic(2),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
