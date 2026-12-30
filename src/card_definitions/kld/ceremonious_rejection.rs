pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::ColorlessSpell), &[Instruction::Counter]),
    ..CardRules::EMPTY
};
