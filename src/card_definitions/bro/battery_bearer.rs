pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ManaValueMinimum {
                filter: &CastFilter::Artifact,
                minimum: 6,
            },
            ordinal: None,
        },
        &[Instruction::draw(1)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::Controlled(CREATURE_KIND),
            ManaProduction::Tagged {
                production: &ManaProduction::colorless(1),
                quality: &ManaQuality::restricted(ManaRestriction::ExceptNonArtifactSpells),
            },
        )],
    }],
    ..CardRules::EMPTY
};
