pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::MulticoloredSpell), &[Instruction::Counter]),
    ..CardRules::EMPTY
};
