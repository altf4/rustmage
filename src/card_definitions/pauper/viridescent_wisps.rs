pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(colors::GREEN),
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
