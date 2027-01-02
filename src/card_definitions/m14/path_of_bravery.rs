pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter::YOURS],
            value: StatValue::ControllerLifeAboveStarting { minimum: 0 },
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YouAttack,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::AllAttackingCreatures),
        )],
    )],
    ..CardRules::EMPTY
};
