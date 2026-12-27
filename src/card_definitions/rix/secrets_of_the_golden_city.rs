// Direct typed behavior from the paired Oracle and pinned XMage sources.
const BLESSED: StepGuard = StepGuard::Expression {
    value: StatValue::HasCitysBlessing,
    minimum: Some(1),
    maximum: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Ascend,
            Instruction::If {
                guard: BLESSED,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::Skip(1),
            Instruction::Draw(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
