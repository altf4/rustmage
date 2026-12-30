// Authored from pinned Oracle and complete XMage source; awaiting rules tests.
const KEYWORDS: Keywords = Keywords::FLYING.union(Keywords::TRAMPLE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: KEYWORDS,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::search_required(SearchSpec {
            filter: SearchFilter::Any,
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: false,
        }),
        Instruction::DiscardRandom(PlayerSet::Controller, 1),
    ])],
    ..CardRules::EMPTY
};
