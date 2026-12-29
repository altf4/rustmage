// Direct typed behavior from complete pinned Oracle and XMage sources.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::CreatureGroupBonus {
        filters: &[CreatureFilter::OTHER_YOURS.with_subtype("Kithkin")],
        stats: Stats {
            power: 1,
            toughness: 1,
        },
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfLeaves,
        &[Instruction::ReturnLinkedExileToHand],
    )],
    static_groups: GROUPS,
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::BeholdAndExile,
            filter: SacrificeFilter {
                other: true,
                subtype: Some("Kithkin"),
                ..SacrificeFilter::ANY
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
