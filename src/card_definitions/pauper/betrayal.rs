pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::OPPOSING_CREATURE)),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND,
        relation: CastRelation::Opponent,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureBecomesTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],

    ..CardRules::EMPTY
};
