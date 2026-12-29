pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                subtype: Some("Vampire"),
                ..CreatureFilter::OTHER_YOURS
            }],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Madness,
        targets: TargetPlan::NONE,
        program: &[Instruction::OfferMadnessCast(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 2,
        })],
    }],
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
