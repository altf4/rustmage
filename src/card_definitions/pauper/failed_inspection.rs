pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[
            Instruction::Counter,
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    ),
    ..CardRules::EMPTY
};
