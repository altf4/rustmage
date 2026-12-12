// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    entry: EntryTapped::Always,
    ..CardRules::EMPTY
};
