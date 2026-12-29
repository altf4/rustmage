// Directly authored from the pinned Oracle and XMage implementation.
const PROWESS: TriggeredAbility = TriggeredAbility::PROWESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    deck_limit: None,
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::ward::<2>(), PROWESS, PROWESS],
    ..CardRules::EMPTY
};
