pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            },
            Instruction::Untap(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
