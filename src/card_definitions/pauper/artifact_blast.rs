pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::spell(16)), &[Instruction::Counter]),
    ..CardRules::EMPTY
};
