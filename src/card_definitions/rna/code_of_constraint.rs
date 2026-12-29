pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, -4, 0),
            Instruction::draw(1),
            Instruction::IfCastDuringYourMainPhase { skip: 2 },
            Instruction::Tap(Subject::Targets),
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
