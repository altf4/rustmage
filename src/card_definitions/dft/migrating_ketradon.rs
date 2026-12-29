// Full Oracle and pinned XMage reviewed; typed costs, events and keyword contracts.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(4)])],
    activated: &[ActivatedAbility::cycling(generic(2))],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
