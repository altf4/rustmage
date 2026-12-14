pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Tap,
            Instruction::Mill(PlayerSet::TargetController, MillAmount::Fixed(2)),
            Instruction::PreventNextControllerUntap(Subject::Targets),
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
