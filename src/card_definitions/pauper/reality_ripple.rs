pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(19)), &[Instruction::PhaseOut(Subject::Targets)]),
    ..CardRules::EMPTY
};
