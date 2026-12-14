pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Scry(3),
            Instruction::RevealTopDrawIf(LibrarySelectionFilter::Kinds(1 | 2)),
        ],
    ),
    ..CardRules::EMPTY
};
