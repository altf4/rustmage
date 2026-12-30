pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::LAND),
        program: &[
            Instruction::SetFixedBasicLandType(BasicLandType::Swamp),
            Instruction::ExileGraveyardArrival {
                from: TriggerObject::Source,
                result: ArrivalExile::Only,
            },
        ],
    }],
    ..CardRules::EMPTY
};
