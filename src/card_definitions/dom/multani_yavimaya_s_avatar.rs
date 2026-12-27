const LANDS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::CountUnion(&[
        CountFilter {
            zone: CountZone::Battlefield,
            relation: 0,
            kind: 2,
            exclude: 0,
            subtype: None,
            basic: false,
            other: false,
            cards_only: false,
        },
        CountFilter {
            zone: CountZone::Graveyard,
            relation: 0,
            kind: 2,
            exclude: 0,
            subtype: None,
            basic: false,
            other: false,
            cards_only: true,
        },
    ]),
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, LANDS)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[LANDS],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 0, 1, 0],

            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnLands(2),
                filter: SacrificeFilter {
                    kinds: 2,
                    keywords: Keywords::NONE,
                    source_only: false,
                    other: false,
                    nonland: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
