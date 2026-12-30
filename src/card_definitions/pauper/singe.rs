pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(1),
            Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(colors::BLACK),
                duration: AnimationDuration::EndOfTurn,
            },
        ],
    ),
    ..CardRules::EMPTY
};
