pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::PERMANENT), &[Instruction::RETURN_TO_HAND]),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
