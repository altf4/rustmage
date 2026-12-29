const VIGILANCE: KeywordGrant = KeywordGrant::matching(CreatureFilter::YOURS, Keywords::VIGILANCE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(VIGILANCE),
            StaticAbilityFragment::tap_mana(
                ManaRecipients::Controlled(CREATURE_KIND),
                ManaProduction::Tagged {
                    production: &ManaProduction::any_color(1),
                    quality: &ManaQuality::restricted(ManaRestriction::CreatureSpells),
                },
            ),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureManaSpent {
            minimum: printed_nonzero!(3),
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Creature,
                ordinal: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
