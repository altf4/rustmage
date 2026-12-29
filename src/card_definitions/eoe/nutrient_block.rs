pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::FOOD],
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};
