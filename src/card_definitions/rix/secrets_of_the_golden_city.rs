// Direct typed behavior from the paired Oracle and pinned XMage sources.
const BLESSED: StepGuard = StepGuard::at_least(StatValue::HasCitysBlessing, 1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Ascend,
            Instruction::If {
                guard: BLESSED,
                skip: 2,
            },
            Instruction::draw(3),
            Instruction::Skip(1),
            Instruction::draw(2),
        ],
    ),
    ..CardRules::EMPTY
};
