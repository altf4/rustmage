pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(16))),
    aura: Some(AuraSpec {
        kinds: 16,
        relation: -1,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedPermanentBecomesTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddPoison(PlayerSet::EventObjectController, 1)],
    }],

    ..CardRules::EMPTY
};
