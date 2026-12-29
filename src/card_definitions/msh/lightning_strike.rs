// Direct typed obligations reviewed against complete Oracle and pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Any), &[Instruction::damage(3)]),
    ..CardRules::EMPTY
};
