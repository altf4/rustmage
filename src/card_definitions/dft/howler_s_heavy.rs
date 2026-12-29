pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: one(TargetRule::CreatureOrVehicle(CastRelation::Opponent)),
        program: &[Instruction::grow(Subject::Targets, -3, 0)],
    }],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        1,
        &[ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
