pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(0)),
        &[
            Instruction::RemoveUpToTargetCounters(5),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
