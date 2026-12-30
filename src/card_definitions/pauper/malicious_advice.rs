pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            object(CREATURE_KIND | LAND_KIND | ARTIFACT_KIND),
        ),
        &[
            Instruction::TargetsExactlyX,
            Instruction::Tap(Subject::Targets),
            Instruction::LoseLife(PlayerSet::Controller, AmountValue::ChosenX),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
