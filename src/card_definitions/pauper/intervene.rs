pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellTargetsCreature),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
