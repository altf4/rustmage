pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(TargetRule::in_your_graveyard(LAND_KIND)),
        program: &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
    }],
    ..CardRules::EMPTY
};
