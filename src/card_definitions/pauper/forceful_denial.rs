pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::SPELL), &[Instruction::Counter]),
    triggers: &[TriggeredAbility::CASCADE],
    ..CardRules::EMPTY
};
