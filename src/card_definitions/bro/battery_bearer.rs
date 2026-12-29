pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ManaValueMinimum {
                filter: &CastFilter::Artifact,
                minimum: 6,
            },
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::Controlled(CREATURE_KIND),
            ManaProduction::Tagged {
                production: &ManaProduction::Fixed([0, 0, 0, 0, 0, 1]),
                quality: &ManaQuality::restricted(ManaRestriction::ExceptNonArtifactSpells),
            },
        )],
    }],
    ..CardRules::EMPTY
};
