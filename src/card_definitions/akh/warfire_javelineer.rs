// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter {
                zone: CountZone::Graveyard,
                relation: 0,
                kind: 4 | 8,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: true,
            },
        )))],
    }],
    ..CardRules::EMPTY
};
