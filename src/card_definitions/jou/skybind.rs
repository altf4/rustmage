pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SELF_OR_YOUR_ENCHANTMENT_ENTERS,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::WithoutKinds(ENCHANTMENT_KIND),
        }),
        program: &[Instruction::BlinkExiledTargetsUntilEndStep],
    }],
    ..CardRules::EMPTY
};
