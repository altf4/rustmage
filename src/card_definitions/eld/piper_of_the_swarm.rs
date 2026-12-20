const MENACE: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: Some("Rat"),
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    source_only: false,
    own_turn: false,
    keywords: Keywords::MENACE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(0, MENACE)],
    }],
    extras: &CardExtras {
        keyword_grants: &[MENACE],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
            cost: ActivationCost {
                generic: 1,
                colored: [0, 0, 1, 0, 0, 0],
                tap: true,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card(5268),
                amount: 1,
                tapped: false,
            }],
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
            cost: ActivationCost {
                generic: 2,
                colored: [0, 0, 2, 0, 0, 0],
                tap: true,
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificePermanents(3),
                    filter: SacrificeFilter {
                        kinds: 0,
                        keywords: Keywords::NONE,
                        nonland: false,
                        source_only: false,
                        other: false,
                        subtype: Some("Rat"),
                        tokens: None,
                        artifact_enchantment_or_token: false,
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            }],
        },
    ],
    ..CardRules::EMPTY
};
