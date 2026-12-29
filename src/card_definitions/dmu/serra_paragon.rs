pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayFromGraveyardOnceEachOwnTurn {
            spells: CastFilter::Permanent,
            maximum_mana_value: Some(3),
            lands: true,
            granted_trigger: Some(0),
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfDies),
        &[
            Instruction::ExileGraveyardArrival {
                from: TriggerObject::Source,
                result: ArrivalExile::Only,
            },
            Instruction::gain_life(2),
        ],
    )],
    ..CardRules::EMPTY
};
