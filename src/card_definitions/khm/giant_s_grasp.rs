pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::your_permanent(0),
        predicate: &TargetPredicate::Subtype("Giant"),
    })),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: CastRelation::You,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::NONLAND_PERMANENT),
        program: &[Instruction::GainControlTargetsUntilSourceLeaves],
    }],
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Giant"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
