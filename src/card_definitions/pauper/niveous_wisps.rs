pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(1),
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::Tap,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
