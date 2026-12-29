pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_discard(1, 1),
        Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::AnyOf(&[SearchFilter::Land, SearchFilter::Kinds(BATTLE_KIND)]),
            1,
        )),
    ])],
    ..CardRules::EMPTY
};
