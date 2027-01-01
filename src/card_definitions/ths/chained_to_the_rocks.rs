pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::your_permanent(0),
        predicate: &TargetPredicate::Subtype("Mountain"),
    })),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: CastRelation::You,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Mountain"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
