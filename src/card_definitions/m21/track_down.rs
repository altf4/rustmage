pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::scry(3),
            Instruction::RevealTopDrawIf(LibrarySelectionFilter::Kinds(1 | 2)),
        ],
    ),
    ..CardRules::EMPTY
};
