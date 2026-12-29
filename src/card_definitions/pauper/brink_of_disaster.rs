pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(CREATURE_KIND | LAND_KIND))),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND | LAND_KIND,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedPermanentBecomesTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanent],
    }],

    ..CardRules::EMPTY
};
