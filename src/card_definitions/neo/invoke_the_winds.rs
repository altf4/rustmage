pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 16)),
        &[
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            },
            Instruction::Untap,
        ],
    ),
    ..CardRules::EMPTY
};
