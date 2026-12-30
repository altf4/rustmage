pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::TargetsExactlyX,
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
