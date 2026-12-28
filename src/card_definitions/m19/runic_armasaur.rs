pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::NonmanaBattlefieldAbilityActivatedBy {
            relation: CastRelation::Opponent,
            kinds: 1 | 2,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::MayDraw { skip: 1 }, Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
