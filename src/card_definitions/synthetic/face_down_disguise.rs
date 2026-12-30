// Copiable characteristics of a face-down disguise spell or permanent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::ward::<2>()],
    ..CardRules::EMPTY
};
