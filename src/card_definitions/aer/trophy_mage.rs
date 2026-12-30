pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::KindsManaValue {
                kinds: ARTIFACT_KIND,
                minimum: 3,
                maximum: 3,
            },
            1,
        )),
    ])],
    ..CardRules::EMPTY
};
