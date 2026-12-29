// Direct typed behavior from the paired Oracle and pinned XMage sources.
const BLESSED: StepGuard = StepGuard::at_least(StatValue::HasCitysBlessing, 1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::Ascend,
            Instruction::If {
                guard: BLESSED,
                skip: 3,
            },
            Instruction::may(2),
            Instruction::PutTargetsInLibrary(LibraryPosition::TOP),
            Instruction::Skip(1),
            Instruction::RETURN_TO_HAND,
        ],
    ),
    ..CardRules::EMPTY
};
