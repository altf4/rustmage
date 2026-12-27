pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: -4,
                toughness: 0,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::IfCastDuringYourMainPhase { skip: 2 },
            Instruction::Tap,
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
