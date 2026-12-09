const VIGILANCE: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: None,
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    source_only: false,
    own_turn: false,
    keywords: Keywords::VIGILANCE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(0, VIGILANCE),
            StaticAbilityFragment::ControlledPermanentTapMana {
                kinds: 1,
                production: ManaProduction::Tagged {
                    production: &ManaProduction::any_color(1),
                    quality: &ManaQuality {
                        restriction: ManaRestriction::CreatureSpells,
                        spell_bonus: ManaSpellBonus::None,
                        retention: ManaRetention::Step,
                    },
                },
            },
        ],
    }],
    extras: &CardExtras {
        keyword_grants: &[VIGILANCE],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureManaSpent {
            minimum: std::num::NonZeroU64::new(3).unwrap(),
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Creature,
                ordinal: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
