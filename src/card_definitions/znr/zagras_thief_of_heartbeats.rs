const PARTY_DISCOUNT: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::PartySize,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const DEATHTOUCH: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: true,
        subtype: None,
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    source_only: false,
    own_turn: false,
    keywords: Keywords::DEATHTOUCH,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING
        .union(Keywords::DEATHTOUCH)
        .union(Keywords::HASTE),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(0, PARTY_DISCOUNT)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(0, DEATHTOUCH)],
        },
    ],
    extras: &CardExtras {
        cost_reductions: &[PARTY_DISCOUNT],
        keyword_grants: &[DEATHTOUCH],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureCombatDamagesPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanent],
    }],
    ..CardRules::EMPTY
};
