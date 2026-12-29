const TOKENS: CreatureFilter = CreatureFilter {
    tokens: Some(true),
    ..CreatureFilter::YOURS
};
const GRANT: KeywordGrant =
    KeywordGrant::matching(TOKENS, Keywords::FIRST_STRIKE).during_your_turn();
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::FIRST_STRIKE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(GRANT),
            StaticAbilityFragment::CreatureGroupScaling {
                filters: &[TOKENS],
                value: StatValue::ControllerTurn,
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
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
            Instruction::create_tokens(Card(6677), 1),
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
