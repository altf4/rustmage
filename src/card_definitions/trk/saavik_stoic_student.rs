// Complete Oracle behavior, checked against pinned XMage or official release notes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        program: &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::DistinctControlledCreatureTypesExcept("Borg"),
        ))],
    }],
    ..CardRules::EMPTY
};
