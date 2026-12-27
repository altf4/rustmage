const CREATURES: CreatureFilter = CreatureFilter {
    relation: 0,
    other: false,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: false,
    tokens: None,
    artifact: false,
};
const BLESSING: StaticModifier = StaticModifier {
    own_turn: false,
    requires_life_gain: false,
    filter: CREATURES,
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};
const CURSE: StaticModifier = StaticModifier {
    filter: CreatureFilter {
        relation: 1,
        ..CREATURES
    },
    stats: Stats {
        power: -1,
        toughness: -1,
    },
    ..BLESSING
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::StaticModifier(0, BLESSING)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::StaticModifier(1, CURSE)],
        },
    ],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [1, 0, 1, 0, 0, 0],
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 0,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::ExileGraveTargets,
            Instruction::IfExiledCreature { skip: 1 },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5477),
                amount: 1,
                tapped: false,
            },
        ],
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        static_modifiers: &[BLESSING, CURSE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
