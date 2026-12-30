// Direct typed behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::your_permanent(LAND_KIND),
        predicate: &TargetPredicate::Basic,
    })),
    aura: Some(AuraSpec {
        kinds: LAND_KIND,
        relation: CastRelation::You,
    }),
    extras: &CardExtras {
        enchant_basic: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    ..CardRules::EMPTY
};
