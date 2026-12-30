// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::to_battlefield(
            SearchFilter::AllOf(&[SearchFilter::Land, SearchFilter::Subtype("Forest")]),
            1,
            false,
        ),
    )])],
    ..CardRules::EMPTY
};
