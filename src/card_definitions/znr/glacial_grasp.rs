pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Tap,
            Instruction::Mill(PlayerSet::TargetController, MillAmount::Fixed(2)),
            Instruction::PreventNextControllerUntap(Subject::Targets),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
