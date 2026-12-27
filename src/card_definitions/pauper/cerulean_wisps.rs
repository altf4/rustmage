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
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
