pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::NonmanaBattlefieldAbilityActivatedBy {
            relation: CastRelation::Opponent,
            kinds: CREATURE_KIND | LAND_KIND,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::may(1), Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
