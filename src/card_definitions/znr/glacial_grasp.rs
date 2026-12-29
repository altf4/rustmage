pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Tap,
            Instruction::mill(PlayerSet::TargetController, 2),
            Instruction::PreventNextControllerUntap(Subject::Targets),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
