// Direct typed behavior from the paired Oracle and pinned XMage sources.
const BLESSED: StepGuard = StepGuard::Expression {
    value: StatValue::HasCitysBlessing,
    minimum: Some(1),
    maximum: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::Ascend,
            Instruction::If {
                guard: BLESSED,
                skip: 3,
            },
            Instruction::May { skip: 2 },
            Instruction::TopLibrary,
            Instruction::Skip(1),
            Instruction::ReturnToHand,
        ],
    ),
    ..CardRules::EMPTY
};
