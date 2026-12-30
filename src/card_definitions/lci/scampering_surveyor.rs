// Direct typed behavior from the paired Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::to_battlefield(
            SearchFilter::AnyOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Cave")]),
            1,
            true,
        ),
    )])],
    ..CardRules::EMPTY
};
