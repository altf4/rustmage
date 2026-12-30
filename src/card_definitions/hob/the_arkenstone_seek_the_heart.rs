// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::YOURS],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        adventure_identity: Some("The Arkenstone // Seek the Heart"),
        adventure_spell: Some(Card(5411)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
