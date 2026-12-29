pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            2,
            TargetRule::Grouped {
                base: &TargetRule::in_your_graveyard(1),
                constraint: TargetGroupConstraint::TotalManaValueAtMost(3),
            },
        ),
        &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnAllTargetsToBattlefield,
            Instruction::ChooseEntryResultCounter(CounterKind::Deathtouch),
            Instruction::ChooseEntryResultCounter(CounterKind::Menace),
        ],
    ),
    ..CardRules::EMPTY
};
