pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTargetsControlledPermanent),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
