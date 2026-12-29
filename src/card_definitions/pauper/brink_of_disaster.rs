pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(3))),
    aura: Some(AuraSpec {
        kinds: 3,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedPermanentBecomesTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanent],
    }],

    ..CardRules::EMPTY
};
