const TOKENS: CreatureFilter = CreatureFilter {
    relation: 0,
    other: false,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: false,
    tokens: Some(true),
    artifact: false,
};
const BOOST: StaticModifier = StaticModifier {
    own_turn: true,
    requires_life_gain: false,
    filter: TOKENS,
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
const GRANT: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: TOKENS,
    source_only: false,
    own_turn: true,
    keywords: Keywords::FIRST_STRIKE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::FIRST_STRIKE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(0, GRANT),
            StaticAbilityFragment::StaticModifier(0, BOOST),
        ],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PhyrexianActivationCost(ChoiceColor::White),
            Instruction::CreateTokens {
                token: Card(6677),
                amount: 1,
                tapped: false,
            },
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        static_modifiers: &[BOOST],
        keyword_grants: &[GRANT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
