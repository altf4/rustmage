pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(2),
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::Untap,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
