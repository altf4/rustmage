pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::mill(
        PlayerSet::Controller,
        4,
    )])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayFromGraveyardOnceEachOwnTurn {
            spells: CastFilter::CreatureSubtype("Zombie"),
            maximum_mana_value: None,
            lands: false,
            granted_trigger: None,
        }],
    }],
    ..CardRules::EMPTY
};
