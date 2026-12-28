pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 7),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureAttacksWithKeyword {
            relation: CastRelation::Any,
            keyword: Keywords::FLYING,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::MayDraw { skip: 1 }, Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
