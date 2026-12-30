pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::SPELL), &[Instruction::Counter]),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
