// Complete printed obligations from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HASTE).when(StatValue::Count(CountFilter {
                subtype: Some("Goblin"),
                other: true,
                ..CountFilter::controlled(0)
            })),
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                other: true,
                subtype: Some("Goblin"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 1, 1, 0, 0,
        ]))],
    )],
    ..CardRules::EMPTY
};
