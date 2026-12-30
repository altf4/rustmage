pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::LookAtLibraryTops(PlayerSet::Each),
        ],
    ),
    ..CardRules::EMPTY
};
