pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::ARTIFACT), &[Instruction::BottomLibrary]),
    ..CardRules::EMPTY
};
