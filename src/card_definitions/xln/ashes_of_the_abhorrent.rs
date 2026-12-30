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
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::CREATURE_DIES,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
