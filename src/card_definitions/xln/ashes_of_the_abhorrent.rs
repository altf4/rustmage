pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CastFromGraveyardProhibited,
            StaticAbilityFragment::GraveyardActivationsProhibited,
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule::CREATURE_DIES),
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
