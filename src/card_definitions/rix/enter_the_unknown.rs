// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::Explore(Subject::Targets),
            Instruction::AdditionalLandPlays(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
