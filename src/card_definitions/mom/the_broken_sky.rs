const TOKENS: CreatureFilter = CreatureFilter {
    relation: 0,
    other: false,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: false,
    tokens: Some(true),
    artifact: false,
};
const LIFELINK: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: TOKENS,
    source_only: false,
    own_turn: false,
    keywords: Keywords::LIFELINK,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[TOKENS],
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            }],
        },
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(0, LIFELINK)],
        },
    ],
    extras: &CardExtras {
        keyword_grants: &[LIFELINK],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5477),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
