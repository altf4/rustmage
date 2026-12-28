pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::SpellTargetsPlayer), &[Instruction::Counter]),
    ..CardRules::EMPTY
};
