// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::Explore(Subject::Targets),
            Instruction::AdditionalLandPlays(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
