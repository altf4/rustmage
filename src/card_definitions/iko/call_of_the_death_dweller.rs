pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            2,
            TargetRule::Grouped {
                base: &TargetRule::in_your_graveyard(CREATURE_KIND),
                constraint: TargetGroupConstraint::TotalManaValueAtMost(3),
            },
        ),
        &[
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::ChooseEntryResultCounter(CounterKind::Deathtouch),
            Instruction::ChooseEntryResultCounter(CounterKind::Menace),
        ],
    ),
    ..CardRules::EMPTY
};
