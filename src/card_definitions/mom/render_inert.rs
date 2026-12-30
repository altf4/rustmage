pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PERMANENT),
        &[
            Instruction::RemoveUpToTargetCounters(5),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
