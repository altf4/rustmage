pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::spell(1 | 32)), &[Instruction::CounterExile]),
    ..CardRules::EMPTY
};
