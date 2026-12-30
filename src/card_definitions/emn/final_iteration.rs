// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::FLYING,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS.with_subtype("Wizard"),
                Keywords::FLYING,
            ))],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::YOURS.with_subtype("Wizard")],
                stats: Stats {
                    power: 2,
                    toughness: 1,
                },
            }],
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            filter: CastFilter::InstantSorcery,
            relation: CastRelation::You,
            ordinal: None,
        },
        &[Instruction::create_tokens(
            Card::from_catalogue_id(18019),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
