// Directly authored from the complete Oracle and XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::grow(Subject::Targets, 3, 2),
            Instruction::GrantWarpedTargetsKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
        ],
    ),
    ..CardRules::EMPTY
};
