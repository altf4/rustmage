pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec {
            filter: SearchFilter::AnyOf(&[SearchFilter::HasFlashback, SearchFilter::HasDisturb]),
            maximum: 1,
            destination: SearchDestination::Graveyard,
            tapped: false,
            reveal: false,
        }),
    ])],
    ..CardRules::EMPTY
};
